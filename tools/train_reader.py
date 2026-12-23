# /// script
# requires-python = ">=3.10"
# dependencies = ["torch", "numpy"]
# ///
"""Reading tagger for a script that leaves vowels out (Persian, Urdu: src/reader.rs): a character-level transformer encoder with
three heads per letter. Same block and weight file as the other context taggers (tools/g2pt_common.py, src/tagger.rs).

  cons    what the letter itself is read as, out of the readings its letter has in the data (`letter_cons`)
  vow     the unwritten vowel after it
  stress  1 = the consonant is doubled

Rows (tools/fa_align.py): jsonl {"t", "c": [..], "v": [..], "g": "0100", "k": bucket, "src"} (null = not known, not trained); bucket 0 is the test split and
is never read here. --words FILE adds isolated words in the same format.

usage: uv run tools/train_reader.py ROWS.jsonl OUTDIR --name fa [--words W.jsonl] [--d 192 --layers 6 --ff 576 ...]
"""
from __future__ import annotations

import argparse
import collections
import json
import os
import random
import sys
import time

import torch
import torch.nn as nn
import torch.nn.functional as F

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from g2pt_common import Block, write_g2pt  # noqa: E402

PAD, UNK = 0, 1
NONE = 255  # a letter whose reading the data does not know
ZWNJ = "‌"


class Reader(nn.Module):
    def __init__(self, n_vocab, n_cons, n_vow, d, heads, layers, ff, max_len, drop=0.1):
        super().__init__()
        self.emb = nn.Embedding(n_vocab, d)
        self.pos = nn.Embedding(max_len, d)
        self.enc = nn.ModuleList([Block(d, heads, ff, drop) for _ in range(layers)])
        self.norm = nn.LayerNorm(d)
        self.cons = nn.Linear(d, n_cons)
        self.vow = nn.Linear(d, n_vow)
        self.stress = nn.Linear(d, 2)
        self.drop = nn.Dropout(drop)

    def forward(self, ids):
        x = self.drop(self.emb(ids) + self.pos(torch.arange(ids.size(1), device=ids.device)))
        pad = ids == PAD
        for b in self.enc:
            x = b(x, pad)
        x = self.norm(x)
        return self.cons(x), self.vow(x), self.stress(x)


def augment(r, rng):
    """Spelling as people type it: a ZWNJ left out or typed as a space, no punctuation."""
    t = r[0]
    z = rng.random()
    if (z > 0.2 or ZWNJ not in t) and z > 0.08:
        return r
    space = rng.random() < 0.5
    keep, out = [], []
    for i, ch in enumerate(t):
        if ch == ZWNJ and z <= 0.2:
            if not space:
                continue
            ch = " "
        if z <= 0.08 and ch in ".،؛:!؟\"«»()-":
            continue
        keep.append(i)
        out.append(ch)
    if not any(ch.isalpha() for ch in out):
        return r
    return ("".join(out), *(bytes(x[i] for i in keep) for x in r[1:]))


def joined(rows, rng, share, max_len):
    """The rows of one epoch: a share of them as runs of sentences up to `max_len`, so that every position is trained."""
    if not share:
        return rows
    idx = list(range(len(rows)))
    rng.shuffle(idx)
    n = int(len(idx) * share)
    out, run = [rows[i] for i in idx[n:]], []
    size, limit = 0, rng.randint(80, max_len)
    for i in idx[:n]:
        if run and size + len(rows[i][0]) + 1 > limit:
            out.append(tuple((" " if k == 0 else b"\0").join(r[k] for r in run) for k in range(4)))
            run, size, limit = [], 0, rng.randint(80, max_len)
        run.append(rows[i])
        size += len(rows[i][0]) + 1
    if run:
        out.append(tuple((" " if k == 0 else b"\0").join(r[k] for r in run) for k in range(4)))
    return out


def batches(rows, enc, max_len, tokens, rng, shuffle):
    idx = list(range(len(rows)))
    idx.sort(key=lambda i: len(rows[i][0]) + (rng.random() * 6 if shuffle else 0))
    chunks, cur, m = [], [], 0
    for i in idx:
        n = min(len(rows[i][0]), max_len)
        if cur and max(m, n) * (len(cur) + 1) > tokens:
            chunks.append(cur)
            cur, m = [], 0
        cur.append(i)
        m = max(m, n)
    if cur:
        chunks.append(cur)
    if shuffle:
        rng.shuffle(chunks)
    for ch in chunks:
        yield enc([augment(rows[i], rng) if shuffle else rows[i] for i in ch], max_len)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("rows")
    ap.add_argument("outdir")
    ap.add_argument("--name", required=True)
    ap.add_argument("--words")
    ap.add_argument("--epochs", type=int, default=8)
    ap.add_argument("--d", type=int, default=192)
    ap.add_argument("--heads", type=int, default=4)
    ap.add_argument("--layers", type=int, default=6)
    ap.add_argument("--ff", type=int, default=576)
    ap.add_argument("--max-len", type=int, default=256)
    ap.add_argument("--ema", type=float, default=0.0, help="evaluate and write the running average of the weights (0.998), not the last ones")
    ap.add_argument("--seed", type=int, default=0)
    ap.add_argument("--drop", type=float, default=0.1)
    ap.add_argument("--tokens", type=int, default=16384)
    ap.add_argument("--lr", type=float, default=1.5e-3)
    ap.add_argument("--dev-n", type=int, default=4000)
    ap.add_argument("--minutes", type=float, default=55)
    ap.add_argument("--join", type=float, default=0.35, help="share of the sentences that are trained in runs of several")
    ap.add_argument("--init", help="continue from this .pt (its .g2p beside it has the tables; same width; with more --layers the added blocks start as the identity)")
    ap.add_argument("--fp16", action="store_true", help="half precision on the GPU (a fixed loss scale)")
    ap.add_argument("--min-label", type=float, default=0.0004, help="readings of a letter rarer than this are dropped with their rows")
    a = ap.parse_args()
    rng = random.Random(a.seed)
    torch.manual_seed(a.seed)
    os.makedirs(a.outdir, exist_ok=True)
    cnt = collections.defaultdict(collections.Counter)
    seen_v = set()
    for l in open(a.rows, encoding="utf8"):
        r = json.loads(l)
        if r["k"] != 0:
            for ch, c in zip(r["t"], r["c"]):
                if c is not None:
                    cnt[ch][c] += 1
            seen_v.update(v for v in r["v"] if v is not None)
    legal = {ch: {c for c, n in cs.items() if n >= max(3, a.min_label * sum(cs.values()))} for ch, cs in cnt.items()}
    cons = [""] + sorted({c for s in legal.values() for c in s} - {""})
    vow = [""] + sorted(seen_v - {""})
    ci, vi = {c: i for i, c in enumerate(cons)}, {v: i for i, v in enumerate(vow)}

    if a.init:  # the tables of the first training
        b = open(a.init[:-3] + ".g2p", "rb").read()
        head = json.loads(b[8 : 8 + int.from_bytes(b[4:8], "little")])
        cons, vow = head["cons_vocab"], head["vow_vocab"]
        legal = {ch: {cons[i] for i in ids} for ch, ids in head["letter_cons"].items()}
        legal.update({ch: {""} for ch in cnt if ch not in legal})
        ci, vi = {c: i for i, c in enumerate(cons)}, {v: i for i, v in enumerate(vow)}

    def load(path):
        # compact rows (text, consonant ids, vowel ids, doubling), the corpus is large
        out = []
        for l in open(path, encoding="utf8"):
            r = json.loads(l)
            if r["k"] != 0 and any(ch.isalpha() for ch in r["t"]) and all(c is None or c in legal.get(ch, ()) for ch, c in zip(r["t"], r["c"])):
                out.append((r["t"], bytes(NONE if c is None else ci[c] for c in r["c"]), bytes(NONE if v is None else vi[v] for v in r["v"]),
                            bytes(NONE if c is None else int(g) for c, g in zip(r["c"], r["g"]))))
        return out

    rows = load(a.rows)
    rng.shuffle(rows)
    dev, train = rows[: a.dev_n], rows[a.dev_n:]
    if a.words:
        train += load(a.words)
    chars = sorted(ch for ch, cs in cnt.items() if sum(cs.values()) >= 20)
    vocab = {ch: i + 2 for i, ch in enumerate(chars)}
    if a.init:
        vocab = head["vocab"]
        chars = list(vocab)
    letters = [ch for ch in chars if ch.isalpha() and (not a.init or ch in head["letter_cons"])]
    lc = {ch: sorted(ci[c] for c in legal[ch]) for ch in letters}
    mask = torch.full((len(vocab) + 2, len(cons)), True)
    for ch in letters:
        mask[vocab[ch], lc[ch]] = False
    mask[[i for i in range(len(vocab) + 2) if mask[i].all()]] = False
    device = "cuda" if torch.cuda.is_available() else "mps" if torch.backends.mps.is_available() else "cpu"
    mask = mask.to(device)
    isl = set(letters)

    def enc(rs, max_len):
        # widths in steps of 8: fewer tensor shapes for the GPU to compile and to keep
        L = min((max(len(r[0]) for r in rs) + 7) // 8 * 8, max_len)
        ids, yc, yv, yg = [], [], [], []
        for t, c, v, g in rs:
            t = t[:L]
            p = [-100] * (L - len(t))
            ids.append([vocab.get(x, UNK) for x in t] + [PAD] * len(p))
            ok = [x in isl for x in t]
            for y, lab in ((yc, c), (yv, v), (yg, g)):
                y.append([k if o and k != NONE else -100 for k, o in zip(lab, ok)] + p)
        return [torch.tensor(x) for x in (ids, yc, yv, yg)]

    cfg = dict(d=a.d, heads=a.heads, layers=a.layers, ff=a.ff, max_len=a.max_len, n_vocab=len(vocab) + 2, n_cons=len(cons), n_vow=len(vow))
    model = Reader(cfg["n_vocab"], len(cons), len(vow), a.d, a.heads, a.layers, a.ff, a.max_len, a.drop).to(device)
    if a.init:
        old = {k: v.float() for k, v in torch.load(a.init, map_location="cpu", weights_only=True).items()}
        have = 1 + max(int(k.split(".")[1]) for k in old if k.startswith("enc."))
        at = {i: int((i + 0.5) * a.layers / have) for i in range(have)}
        new = {k: v for k, v in model.state_dict().items() if k.startswith("enc.")}
        for k in new:
            if int(k.split(".")[1]) not in at.values() and k.split(".", 2)[2] in ("sa.o.weight", "sa.o.bias", "ff2.weight", "ff2.bias"):
                new[k] = torch.zeros_like(new[k])
        for k, v in old.items():
            q = k.split(".", 2)
            new[f"enc.{at[int(q[1])]}.{q[2]}" if q[0] == "enc" else k] = v
        model.load_state_dict(new)
    print(f"train {len(train)} dev {len(dev)} vocab {len(vocab)} cons {cons} vow {vow} params {sum(p.numel() for p in model.parameters())/1e6:.2f}M {device}", flush=True)
    avg = {k: v.detach().clone() for k, v in model.state_dict().items()} if a.ema else None
    opt = torch.optim.AdamW(model.parameters(), lr=a.lr, weight_decay=0.01, betas=(0.9, 0.98))
    per = sum(min(len(r[0]), a.max_len) for r in train) / a.tokens * 1.03
    t0 = time.time()
    scale = 4096.0 if a.fp16 else 1.0
    best, step, bad_time = -1.0, 0, False

    @torch.no_grad()
    def evaluate(tag):
        nonlocal best
        if avg:
            last = {k: v.detach().clone() for k, v in model.state_dict().items()}
            model.load_state_dict(avg)
        model.eval()
        ok = n = wok = wn = 0
        for ids, yc, yv, yg in batches(dev, enc, a.max_len, a.tokens, rng, False):
            i = ids.to(device)
            lc_, lv, lg = model(i)
            pc = lc_.masked_fill(mask[i], -1e9).argmax(-1).cpu()
            good = (pc == yc) & (lv.argmax(-1).cpu() == yv) & (lg.argmax(-1).cpu() == yg)
            m = yc != -100
            ok += int((good & m).sum())
            n += int(m.sum())
            sp = vocab.get(" ", UNK)
            w = torch.cumsum(ids == sp, 1) + torch.arange(ids.size(0))[:, None] * 1000
            bad = torch.unique(w[m & ~good])
            al = torch.unique(w[m])
            wok += len(al) - len(bad)
            wn += len(al)
        model.train()
        acc = ok / n
        print(f"{tag} step {step} letters {acc:.4f} words {wok/wn:.4f} {(time.time()-t0)/60:.1f} min", flush=True)
        if acc > best:
            best = acc
            torch.save(model.state_dict(), os.path.join(a.outdir, a.name + ".pt"))
            for int8 in (False, True):
                head = {"magic": "G2PT", "config": cfg, "vocab": vocab, "cons_vocab": cons, "vow_vocab": vow, "letter_cons": lc, "tensors": []}
                write_g2pt(model.state_dict(), head, os.path.join(a.outdir, a.name + ("-int8" if int8 else "") + ".g2p"), int8)
        if avg:
            model.load_state_dict(last)

    total = int(per * a.epochs)
    done = False
    for ep in range(a.epochs):
        tot = k = 0
        for ids, yc, yv, yg in batches(joined(train, rng, a.join, a.max_len), enc, a.max_len, a.tokens, rng, True):
            # one cosine over the epochs or the minutes, whichever ends first
            x = max(step / total, (time.time() - t0) / 60 / a.minutes)
            if x >= 1:
                done = True
                break
            lr = a.lr * min(1, (step + 1) / (100 if a.init else 600)) * (0.02 + 0.98 * 0.5 * (1 + __import__("math").cos(3.14159265 * x)))
            for g in opt.param_groups:
                g["lr"] = lr
            ids, yc, yv, yg = (t.to(device) for t in (ids, yc, yv, yg))
            with torch.autocast(device, dtype=torch.float16, enabled=a.fp16):
                lc_, lv, lg = model(ids)
            lc_, lv, lg = lc_.float().masked_fill(mask[ids], -1e4), lv.float(), lg.float()
            loss = F.cross_entropy(lc_.flatten(0, 1), yc.flatten(), ignore_index=-100) \
                + F.cross_entropy(lv.flatten(0, 1), yv.flatten(), ignore_index=-100, label_smoothing=0.03) \
                + F.cross_entropy(lg.flatten(0, 1), yg.flatten(), ignore_index=-100)
            opt.zero_grad(set_to_none=True)
            # the gradients of a mean over 16k letters are below what fp16 holds
            (loss * scale).backward()
            for p in model.parameters():
                p.grad.div_(scale)
            gn = nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            if torch.isfinite(gn):
                opt.step()
                if avg:
                    keep = min(a.ema, (step + 1) / (step + 10))
                    for name, v in model.state_dict().items():
                        avg[name].lerp_(v, 1 - keep)
            step += 1
            if step % 200 == 0 and device == "mps":
                torch.mps.empty_cache()
            if step % 50 == 0:
                tot += loss.item()
                k += 1
            if step % 200 == 0:
                print(f"ep {ep+1} step {step}/{total} loss {tot/max(k,1):.4f} lr {lr:.2e} {step/(time.time()-t0):.1f}/s", flush=True)
        evaluate(f"ep {ep+1}")
        if done:
            break
    print("best", best, "minutes", (time.time() - t0) / 60)


if __name__ == "__main__":
    main()
