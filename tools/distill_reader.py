# /// script
# requires-python = ">=3.10"
# dependencies = ["torch", "numpy"]
# ///
"""A small reading model (src/reader.rs) that learns to read as a larger one does, from plain text.

The small one has fewer and narrower blocks, and tables added to its input, which cost next to nothing to look up: of the letters around
each letter (`near.weight`), of the 16,000 most frequent words of the text, and of the words beside a word (`words.weight`, `side.weight`;
src/tagger.rs). It is trained on what the large model answers (the probabilities of all legal classes of every letter) for windows cut as
src/reader.rs cuts them: the text itself, and the text with words changed for others, without ZWNJ or punctuation, and in pieces.

--rows FILE: sentences with the reading of every letter (tools/fa_align.py; its test part is not used). Where the text has them, and in pieces of two
to six words cut out of them, the answer to learn is half the large model's, half this one. (The large model loses the ezafe of phrases
that stand alone.) The last letter of a piece has no such reading: its ezafe depends on the word that was cut off.

--hold FILE: lines that are not trained on; the share of their words that the two models read differently is printed.

usage: uv run tools/distill_reader.py LARGE.g2p TEXT.txt OUT.g2p --hold DEV.txt [--rows ALIGNED.jsonl] [--layers 2 --d 128 --ff 384 ...]
"""
import argparse
import collections
import json
import math
import os
import random
import re
import struct
import sys
import time

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fa_align import WRITE_C, WRITE_V  # noqa: E402

WIDTH = 80  # letters of a window, as in src/reader.rs
MARKS = re.compile("[ـً-ْٖ-ٰٙ]")


class Block(nn.Module):
    def __init__(self, d, heads, ff):
        super().__init__()
        self.heads = heads
        self.ln1, self.ln3 = nn.LayerNorm(d), nn.LayerNorm(d)
        self.sa = nn.ModuleDict({k: nn.Linear(d, d) for k in "qkvo"})
        self.ff1, self.ff2 = nn.Linear(d, ff), nn.Linear(ff, d)

    def forward(self, x, mask):
        n, length, d = x.shape
        y = self.ln1(x)
        q, k, v = (self.sa[s](y).view(n, length, self.heads, -1).transpose(1, 2) for s in "qkv")
        x = x + self.sa["o"](F.scaled_dot_product_attention(q, k, v, attn_mask=mask).transpose(1, 2).reshape(n, length, d))
        return x + self.ff2(F.relu(self.ff1(self.ln3(x))))


class Net(nn.Module):
    def __init__(self, cfg, words=0):
        super().__init__()
        d, self.rows, self.near_n = cfg["d"], cfg["n_vocab"], cfg.get("near", 0)
        self.emb, self.pos = nn.Embedding(self.rows, d), nn.Embedding(cfg["max_len"], d)
        if self.near_n:
            self.near = nn.Embedding(2 * self.near_n * self.rows, d)
            nn.init.normal_(self.near.weight, std=0.3)
        self.has_words = words > 0
        if words:  # row 0: a word without a row
            self.words = nn.Embedding(words + 1, d)
            nn.init.normal_(self.words.weight, std=0.3)
            self.side = nn.Parameter(torch.full((2, d), 0.3))
        self.enc = nn.ModuleList([Block(d, cfg["heads"], cfg["ff"]) for _ in range(cfg["layers"])])
        self.norm = nn.LayerNorm(d)
        self.cons, self.vow, self.stress = nn.Linear(d, cfg["n_cons"]), nn.Linear(d, cfg["n_vow"]), nn.Linear(d, 2)

    def forward(self, ids, word=None, beside=()):
        length, n = ids.size(1), self.near_n
        x = self.emb(ids) + self.pos(torch.arange(length, device=ids.device))
        padded = F.pad(ids, (n, n))
        for j, by in enumerate(o for o in range(-n, n + 1) if o):
            c = padded[:, n + by : n + by + length]
            x = x + self.near(c + j * self.rows) * (c > 0)[..., None]
        if self.has_words:
            x = x + self.words(word) * (word > 0)[..., None]
            for w, s in zip(beside, self.side):
                x = x + self.words(w) * (w > 0)[..., None] * s
        mask = (ids > 0)[:, None, None, :]
        for b in self.enc:
            x = b(x, mask)
        x = self.norm(x)
        return self.cons(x), self.vow(x), self.stress(x)


def read_g2pt(path):
    b = open(path, "rb").read()
    n = int.from_bytes(b[4:8], "little")
    head, data = json.loads(b[8 : 8 + n]), b[8 + n :]
    at, sd = {t["name"]: t for t in head["tensors"]}, {}
    for name, t in at.items():
        if name.endswith(".scale"):
            continue
        size = int(np.prod(t["shape"]))
        if t.get("dtype") == "i8":
            scale = np.frombuffer(data, "<f4", t["shape"][0], at[name + ".scale"]["offset"])
            v = np.frombuffer(data, np.int8, size, t["offset"]).reshape(t["shape"]) * scale[:, None]
        else:
            v = np.frombuffer(data, "<f4", size, t["offset"]).reshape(t["shape"])
        sd[name] = torch.tensor(np.array(v, dtype=np.float32))
    return head, sd


def write_g2pt(path, head, sd):
    head, blobs, off = {**head, "tensors": []}, [], 0

    def put(name, v, **more):
        nonlocal off
        head["tensors"].append({"name": name, "shape": list(v.shape), "offset": off, **more})
        blobs.append(v.tobytes())
        off += len(blobs[-1])

    for name, v in sd.items():
        v = v.float().cpu().numpy()
        if v.ndim == 2 and not name.startswith(("emb", "pos", "side")):
            scale = np.maximum(np.abs(v).max(1), 1e-8) / 127
            put(name, np.clip(np.round(v / scale[:, None]), -127, 127).astype(np.int8), dtype="i8")
            put(name + ".scale", scale.astype("<f4"))
        else:
            put(name, v.astype("<f4"))
    h = json.dumps(head, ensure_ascii=False, separators=(",", ":")).encode()
    open(path, "wb").write(b"G2PT" + struct.pack("<I", len(h)) + h + b"".join(blobs))


class Text:
    """Lines as windows of the model's characters."""

    def __init__(self, head):
        self.vocab, letters = head["vocab"], "".join(head["letter_cons"])
        self.run, self.letters = re.compile(f"[{letters}]+"), letters
        alt = {"ي": "ی", "ى": "ی", "ك": "ک", "ہ": "ه", "ھ": "ه", "ە": "ه", "ة": "ت", "إ": "ا", "ٱ": "ا", "?": "؟", ",": "،", ";": "؛"}
        self.alt = {k: v for k, v in alt.items() if k not in self.vocab and v in self.vocab}

    def windows(self, line):
        p = MARKS.sub("", line).replace("ۀ", "ه\u200cی").replace("هٔ", "ه\u200cی")
        p = "".join(self.alt.get(c, c) for c in p)
        s = 0
        while s < len(p):
            e = min(s + WIDTH, len(p))
            stop = next((k for k in range(s + 1, e) if p[k].isspace() and p[k - 1] in ".!?؟۔"), None)
            if stop is None and e < len(p):
                stop = next((k for k in range(e - 1, s + (e - s) // 2 - 1, -1) if p[k] == " " and p[k - 1] in "،,؛;:"), None)
                stop = stop or next((k for k in range(e - 1, s, -1) if p[k] == " "), None)
            e = stop + 1 if stop else e
            if self.run.search(p[s:e]):
                yield p[s:e]
            s = e

    def changed(self, t, types, rng):
        z = rng.random()
        if z < 0.45:
            return self.run.sub(lambda m: rng.choice(types) if rng.random() < 0.2 else m[0], t)[:WIDTH]
        if z < 0.6:
            return t.replace("\u200c", rng.choice(["", " "]))
        if z < 0.75:
            return re.sub("[.،؛:!؟?\"«»()]", "", t).strip()
        w = t.split(" ")
        i = rng.randrange(len(w))
        return " ".join(w[i : i + rng.randint(1, 5)])

    def arrays(self, windows, word_id):
        windows = sorted(windows, key=len)
        ids, words = np.zeros((len(windows), WIDTH), np.uint8), np.zeros((len(windows), WIDTH), np.int32)
        for i, t in enumerate(windows):
            ids[i, : len(t)] = [self.vocab.get(c, 1) for c in t]
            for m in self.run.finditer(t):
                words[i, m.start() : m.end()] = word_id.get(m[0], 0)
        return torch.tensor(ids), torch.tensor(words)


def readings(path, head):
    """text -> (class, vowel, doubling) of each character, -1 where it is not known"""
    cons, vow, out = {c: i for i, c in enumerate(head["cons_vocab"])}, {v: i for i, v in enumerate(head["vow_vocab"])}, {}
    for line in open(path, encoding="utf8"):
        r = json.loads(line)
        if r["k"] == 0:
            continue
        c = [cons.get(WRITE_C.get(x, "?"), -1) if ch in head["letter_cons"] else -1 for ch, x in zip(r["t"], r["c"])]
        c = [k if k in head["letter_cons"].get(ch, ()) else -1 for ch, k in zip(r["t"], c)]
        out[r["t"]] = np.array([c, [vow.get(WRITE_V[x], -1) for x in r["v"]], [int(g) for g in r["g"]]], np.int8)
    return out


def piece(t, known, rng):
    """two to six words out of a sentence"""
    at = [0] + [m.end() for m in re.finditer(" ", t)] + [len(t) + 1]
    if len(at) < 4:
        return None
    n = rng.randint(2, min(6, len(at) - 2))
    i = rng.randrange(len(at) - n)
    a, b = at[i], at[i + n] - 1
    known = known[:, a:b].copy()
    known[:, -1] = -1
    return t[a:b], known


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("large")
    ap.add_argument("text")
    ap.add_argument("out")
    ap.add_argument("--hold", required=True)
    ap.add_argument("--rows")
    for name, v in (("d", 128), ("heads", 2), ("layers", 2), ("ff", 384), ("near", 4), ("words", 16000), ("steps", 16000), ("tokens", 30000), ("seed", 0)):
        ap.add_argument("--" + name, type=int, default=v)
    ap.add_argument("--lr", type=float, default=2e-3)
    ap.add_argument("--rest", type=float, default=0.0, help="pause after every step, in parts of its time (a shared GPU)")
    a = ap.parse_args()
    dev = "cuda" if torch.cuda.is_available() else "cpu"
    torch.manual_seed(a.seed)
    rng = random.Random(a.seed)
    head, sd = read_g2pt(a.large)
    old, text = head["config"], Text(head)
    large = Net(old).to(dev).eval().requires_grad_(False)
    large.load_state_dict(sd)

    hold = [x for x in open(a.hold, encoding="utf8").read().split("\n") if x]
    held = set(hold)
    real = list(dict.fromkeys(w for x in open(a.text, encoding="utf8").read().split("\n") if x not in held for w in text.windows(x)))
    count = collections.Counter(m[0] for t in real for m in text.run.finditer(t))
    types = [w for w in count if 1 < len(w) < 20]
    more = [text.changed(t, types, rng) for t in real] + types
    listed = [w for w, n in count.most_common(a.words) if n > 1]
    word_id = {w: i + 1 for i, w in enumerate(listed)}
    known = {t: k for t, k in readings(a.rows, head).items() if len(t) <= WIDTH} if a.rows else {}
    pieces = [p for p in (piece(t, known[t], rng) for t in real if t in known) if p and text.run.search(p[0])]
    known = {**dict(pieces), **known}
    pool = sorted(dict.fromkeys(real + [t for t in more if text.run.search(t)] + [t for t, _ in pieces]), key=len)
    ids, words = (t.to(dev) for t in text.arrays(pool, word_id))
    truth = np.full((len(pool), 3, WIDTH), -1, np.int8)
    for i, t in enumerate(pool):
        if t in known:
            truth[i, :, : len(t)] = known[t]
    dev_ids, dev_words = (t.to(dev) for t in text.arrays([w for x in hold for w in text.windows(x)], word_id))

    # the legal classes of a letter, as places and as a mask
    most = max(map(len, head["letter_cons"].values()))
    legal, absent = torch.zeros(old["n_vocab"], most, dtype=torch.long), torch.ones(old["n_vocab"], most, dtype=torch.bool)
    for c, classes in head["letter_cons"].items():
        legal[text.vocab[c], : len(classes)], absent[text.vocab[c], : len(classes)] = torch.tensor(classes), False
    is_letter, legal, absent = ~absent.all(1).to(dev), legal.to(dev), absent.to(dev)

    def logs(out, x, at):
        c = out[0][at].float().gather(1, legal[x[at]]).masked_fill(absent[x[at]], -1e4)
        return [c.log_softmax(-1), out[1][at].float().log_softmax(-1), out[2][at].float().log_softmax(-1)]

    def beside(x, w):
        """for each letter the word before and the word after its own (0: none)"""
        at = is_letter[x]
        start = at & ~F.pad(at, (1, 0))[:, :-1]
        n = start.cumsum(1) * at
        table = torch.zeros(len(x), WIDTH // 2 + 3, dtype=w.dtype, device=x.device).scatter_(1, n * start, w * start)
        table[:, 0] = 0
        return table.gather(1, (n - 1).clamp(min=0)) * at, table.gather(1, n + 1) * at

    size = lambda x: int((x > 0).sum(1).max())
    amp = lambda: torch.autocast(dev, dtype=torch.bfloat16)
    first = F.pad(is_letter[ids.long()].sum(1).cumsum(0), (1, 0))[:-1]
    answers = []
    with torch.no_grad(), amp():
        for i in range(0, len(ids), 600):
            x = ids[i : i + 600].long()
            x = x[:, : size(x)]
            t1 = time.time()
            at = is_letter[x]
            y = logs(large(x), x, at)
            gold = torch.tensor(truth[i : i + 600, :, : x.size(1)], device=dev).long().permute(1, 0, 2)[:, at]
            place = (legal[x[at]] == gold[0][:, None]) & ~absent[x[at]]
            for q, g in enumerate((place, *(k[:, None] == torch.arange(y[j + 1].size(1), device=dev) for j, k in enumerate(gold[1:])))):
                y[q] = torch.where((gold[0] >= 0)[:, None], (y[q].exp() + g) / 2, y[q].exp()).clamp(min=1e-7).log()
            answers.append(torch.cat(y, 1).half())
            time.sleep((time.time() - t1) * a.rest)
    answers = torch.cat(answers)

    cfg = {"d": a.d, "heads": a.heads, "layers": a.layers, "ff": a.ff, "max_len": WIDTH, "n_vocab": old["n_vocab"], "n_cons": old["n_cons"], "n_vow": old["n_vow"], "near": a.near}
    net, mean = (Net(cfg, len(listed)).to(dev) for _ in range(2))
    mean.load_state_dict(net.state_dict())
    print(f"windows {len(real)} + {len(ids) - len(real)}, letters {len(answers)}, words {len(listed)}, parameters {sum(p.numel() for p in net.parameters())}", flush=True)

    @torch.no_grad()
    def changed():
        bad = n = 0
        for i in range(0, len(dev_ids), 1000):
            x, w = dev_ids[i : i + 1000].long(), dev_words[i : i + 1000].long()
            k = size(x)
            x, w = x[:, :k], w[:, :k]
            at = is_letter[x]
            p, q = (torch.stack([t.argmax(-1) for t in logs(out, x, at)]) for out in (large(x), mean(x, w, beside(x, w))))
            which = ((at & ~F.pad(at, (1, 0))[:, :-1]).cumsum(1) + torch.arange(len(x), device=dev)[:, None] * 100)[at]
            bad, n = bad + len(which[(p != q).any(0)].unique()), n + len(which.unique())
        return bad / n

    def save():
        weights = dict(mean.state_dict())
        if listed:
            weights["words.weight"], weights["side.weight"] = weights["words.weight"][1:], weights.pop("side")
        write_g2pt(a.out, {k: head[k] for k in ("magic", "vocab", "cons_vocab", "vow_vocab", "letter_cons")} | {"config": cfg, "words": listed}, weights)

    lengths = (ids > 0).sum(1).cpu().numpy()
    batches, i = [], 0
    while i < len(ids):
        j = i + max(1, a.tokens // int(lengths[min(i + a.tokens // int(lengths[i]), len(ids) - 1)]))
        batches.append((i, min(j, len(ids))))
        i = j
    opt = torch.optim.AdamW(net.parameters(), lr=a.lr, weight_decay=0.01, betas=(0.9, 0.98))
    todo, t0 = [], time.time()
    for step in range(1, a.steps + 1):
        t1 = time.time()
        if not todo:  # windows of about the same length together, others every time
            o = torch.randperm(len(ids), device=dev)
            o = o[((ids[o] > 0).sum(1) + torch.rand(len(ids), device=dev) * 3).argsort()]
            ids, words, first, todo = ids[o], words[o], first[o], batches[:]
            rng.shuffle(todo)
        i, j = todo.pop()
        x, w = ids[i:j].long(), words[i:j].long()
        k = size(x)
        x, w = x[:, :k], w[:, :k]
        # a tenth of the words have no row, as words that are not listed
        w = w * (torch.rand(len(listed) + 1, device=dev) > 0.1)[w]
        for g in opt.param_groups:
            g["lr"] = a.lr * min(1, step / 300) * (0.01 + 0.99 * 0.5 * (1 + math.cos(math.pi * step / a.steps)))
        at = is_letter[x]
        want = answers[(at.cumsum(1) - 1 + first[i:j, None])[at]].float().split([most, old["n_vow"], 2], 1)
        with amp():
            out = net(x, w, beside(x, w))
        loss = sum(F.kl_div(p, q, reduction="batchmean", log_target=True) for p, q in zip(logs(out, x, at), want))
        opt.zero_grad(set_to_none=True)
        loss.backward()
        nn.utils.clip_grad_norm_(net.parameters(), 1.0)
        opt.step()
        with torch.no_grad():
            for m, p in zip(mean.parameters(), net.parameters()):
                m.lerp_(p, 1 - min(0.999, step / (step + 10)))
        value = loss.item()
        if time.time() - t1 > 2 and step > 5:  # something else stops this program now and then: no pauses of its own
            a.rest = 0.0
        time.sleep((time.time() - t1) * a.rest)
        if step % max(1, a.steps // 6) == 0:
            save()
            print(f"step {step} loss {value:.4f} words read otherwise {changed():.2%} {(time.time() - t0) / 60:.1f} min", flush=True)
    save()


if __name__ == "__main__":
    main()
