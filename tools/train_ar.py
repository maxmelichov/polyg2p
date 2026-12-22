# /// script
# requires-python = ">=3.10"
# dependencies = ["torch", "numpy"]
# ///
"""Arabic diacritization tagger: a character-level transformer encoder that restores the vowel
marks and shadda of undiacritized text.

Same block and weight file as the other context taggers (tools/g2pt_common.py, src/tagger.rs),
so src/ar.rs runs it through `tagger::Tagger`. Heads per character:
  vow    (8): the mark after the letter: - a i u F K D o
  stress (2): shadda
  cons   (1): unused, kept so the file layout matches

Rows: jsonl, one sentence per line: "t" the bare text, "v" one mark code per character (- a i u F K D o),
"s" one digit per character (1 = shadda), "d" the variety tag.

usage: uv run tools/train_ar.py ROWS.jsonl[,MORE.jsonl...] outdir [--d 256 --layers 6 ...]
  the FIRST --heldout rows are the dev set; the best model (by letter accuracy) is exported to
  outdir/ar-diac.g2p (and ar-diac-int8.g2p with --int8).
"""
from __future__ import annotations

import argparse
import json
import os
import random
import sys
import time

import torch
import torch.nn as nn
import torch.nn.functional as F

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from g2pt_common import Block  # noqa: E402

PAD, UNK = 0, 1
VOW = ["-", "a", "i", "u", "F", "K", "D", "o"]
N_CONS, N_VOW = 1, len(VOW)
VI = {c: i for i, c in enumerate(VOW)}
# variety tags, prepended as one character to rows that carry "d" (src/ar.rs adds the same one)
TAGS = {"M": "\ue001", "P": "\ue002", "S": "\ue003", "L": "\ue004", "J": "\ue005", "V": "\ue006"}


def is_letter(c: str) -> bool:
    return "ء" <= c <= "ي" or c in "پڤچگ"


class Student(nn.Module):
    def __init__(self, n_vocab, d=256, heads=4, layers=6, ff=768, max_len=320, drop=0.1):
        super().__init__()
        self.emb = nn.Embedding(n_vocab, d)
        self.pos = nn.Embedding(max_len, d)
        self.enc = nn.ModuleList([Block(d, heads, ff, drop) for _ in range(layers)])
        self.norm = nn.LayerNorm(d)
        self.cons = nn.Linear(d, N_CONS)
        self.vow = nn.Linear(d, N_VOW)
        self.stress = nn.Linear(d, 2)
        self.drop = nn.Dropout(drop)

    def forward(self, ids):
        pos = torch.arange(ids.size(1), device=ids.device)
        x = self.drop(self.emb(ids) + self.pos(pos))
        pad = ids == PAD
        for b in self.enc:
            x = b(x, pad)
        x = self.norm(x)
        return self.vow(x), self.stress(x)


def load_rows(paths, limit=None):
    rows = []
    for path in paths.split(","):
        with open(path, encoding="utf8") as f:
            for line in f:
                r = json.loads(line)
                if "d" in r:
                    r["t"] = TAGS[r["d"]] + r["t"]
                    r["v"] = "-" + r["v"]
                    r["s"] = "0" + r["s"]
                rows.append(r)
                if limit and len(rows) >= limit:
                    break
    return rows


def build_vocab(rows, min_count=3):
    cnt = {}
    for r in rows:
        for ch in r["t"]:
            cnt[ch] = cnt.get(ch, 0) + 1
    chars = sorted(c for c, n in cnt.items() if n >= min_count)
    return {c: i + 2 for i, c in enumerate(chars)}


def make_batches(rows, vocab, max_len, tokens_per_batch, shuffle=True):
    idx = list(range(len(rows)))
    if shuffle:
        random.shuffle(idx)
    idx.sort(key=lambda i: len(rows[i]["t"]) + (random.random() * 8 if shuffle else 0))
    chunks, cur, cur_max = [], [], 0
    for i in idx:
        L = min(len(rows[i]["t"]), max_len)
        if cur and max(cur_max, L) * (len(cur) + 1) > tokens_per_batch:
            chunks.append(cur)
            cur, cur_max = [], 0
        cur.append(i)
        cur_max = max(cur_max, L)
    if cur:
        chunks.append(cur)
    if shuffle:
        random.shuffle(chunks)
    for ch in chunks:
        L = min(max(len(rows[i]["t"]) for i in ch), max_len)
        ids = torch.zeros(len(ch), L, dtype=torch.long)
        yv = torch.full((len(ch), L), -100, dtype=torch.long)
        ys = torch.full((len(ch), L), -100, dtype=torch.long)
        for j, i in enumerate(ch):
            r = rows[i]
            t = r["t"][:L]
            ids[j, : len(t)] = torch.tensor([vocab.get(c, UNK) for c in t])
            for p, c in enumerate(t):
                if is_letter(c):
                    yv[j, p] = VI.get(r["v"][p], 0)
                    ys[j, p] = int(r["s"][p])
        yield ch, ids, yv, ys


@torch.no_grad()
def evaluate(model, rows, vocab, max_len, dev):
    model.eval()
    ok = n = wok = wn = 0
    for ch, ids, yv, ys in make_batches(rows, vocab, max_len, 16000, shuffle=False):
        lv, ls = model(ids.to(dev))
        pv, ps = lv.argmax(-1).cpu(), ls.argmax(-1).cpu()
        m = yv != -100
        good = (pv == yv) & (ps == ys)
        ok += int((good & m).sum())
        n += int(m.sum())
        for j, i in enumerate(ch):
            t = rows[i]["t"][: ids.size(1)]
            p = 0
            while p < len(t):
                if not is_letter(t[p]):
                    p += 1
                    continue
                q = p
                while q < len(t) and is_letter(t[q]):
                    q += 1
                wok += bool(good[j, p:q].all())
                wn += 1
                p = q
    model.train()
    return {"letter_acc": ok / max(n, 1), "word_acc": wok / max(wn, 1)}


def export(model, vocab, path, cfg, int8=False):
    """G2PT file (src/tagger.rs); vow_vocab names the mark classes."""
    import struct
    sd = {k: v.detach().float().cpu().contiguous() for k, v in model.state_dict().items()}
    header = {"magic": "G2PT", "config": cfg, "vocab": vocab, "cons_vocab": ["-"], "vow_vocab": VOW,
              "letter_cons": {}, "tensors": []}
    off, blobs = 0, []
    for k, v in sd.items():
        if int8 and k.endswith(".weight") and v.dim() == 2 and not k.startswith(("emb", "pos")):
            scale = v.abs().amax(dim=1).clamp(min=1e-8) / 127.0
            q = torch.round(v / scale[:, None]).clamp(-127, 127).to(torch.int8)
            header["tensors"].append({"name": k, "shape": list(v.shape), "offset": off, "dtype": "i8"})
            b = q.numpy().tobytes()
            blobs.append(b)
            off += len(b)
            header["tensors"].append({"name": k + ".scale", "shape": [v.shape[0]], "offset": off})
            b = scale.numpy().astype("<f4").tobytes()
            blobs.append(b)
            off += len(b)
            continue
        header["tensors"].append({"name": k, "shape": list(v.shape), "offset": off})
        b = v.numpy().astype("<f4").tobytes()
        blobs.append(b)
        off += len(b)
    hj = json.dumps(header, ensure_ascii=False).encode("utf8")
    with open(path, "wb") as f:
        f.write(b"G2PT")
        f.write(struct.pack("<I", len(hj)))
        f.write(hj)
        for b in blobs:
            f.write(b)
    return os.path.getsize(path)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("outdir")
    ap.add_argument("--epochs", type=int, default=10)
    ap.add_argument("--d", type=int, default=256)
    ap.add_argument("--heads", type=int, default=4)
    ap.add_argument("--layers", type=int, default=6)
    ap.add_argument("--ff", type=int, default=768)
    ap.add_argument("--max-len", type=int, default=320)
    ap.add_argument("--tokens", type=int, default=16384)
    ap.add_argument("--lr", type=float, default=1e-3)
    ap.add_argument("--heldout", type=int, default=3000)
    ap.add_argument("--limit", type=int, default=None)
    ap.add_argument("--hours", type=float, default=99)
    ap.add_argument("--eval-every", type=int, default=1000)
    ap.add_argument("--int8", action="store_true")
    a = ap.parse_args()
    random.seed(0)
    torch.manual_seed(0)
    os.makedirs(a.outdir, exist_ok=True)
    dev = "mps" if torch.backends.mps.is_available() else ("cuda" if torch.cuda.is_available() else "cpu")
    rows = load_rows(a.data, a.limit)
    random.shuffle(rows)
    test, train = rows[: a.heldout], rows[a.heldout:]
    vocab = build_vocab(train)
    json.dump(vocab, open(os.path.join(a.outdir, "vocab.json"), "w", encoding="utf8"), ensure_ascii=False)
    cfg = dict(d=a.d, heads=a.heads, layers=a.layers, ff=a.ff, max_len=a.max_len,
               n_vocab=len(vocab) + 2, n_cons=N_CONS, n_vow=N_VOW)
    model = Student(cfg["n_vocab"], a.d, a.heads, a.layers, a.ff, a.max_len).to(dev)
    nparam = sum(p.numel() for p in model.parameters())
    print(f"train {len(train)} test {len(test)} vocab {len(vocab)} params {nparam/1e6:.2f}M dev {dev} cfg {cfg}", flush=True)
    opt = torch.optim.AdamW(model.parameters(), lr=a.lr, weight_decay=0.01, betas=(0.9, 0.98))
    n_batches = sum(1 for _ in make_batches(train, vocab, a.max_len, a.tokens, shuffle=False))
    total = n_batches * a.epochs
    sched = torch.optim.lr_scheduler.OneCycleLR(opt, max_lr=a.lr, total_steps=total + 10, pct_start=0.05,
                                                anneal_strategy="cos", div_factor=20, final_div_factor=100)
    t0 = time.time()
    best, step = -1.0, 0
    log = open(os.path.join(a.outdir, "train.log"), "a")

    def do_eval(tag):
        nonlocal best
        res = evaluate(model, test, vocab, a.max_len, dev)
        msg = f"{tag} step {step} " + " ".join(f"{k} {v:.4f}" for k, v in res.items()) + f" elapsed {(time.time()-t0)/60:.1f}min"
        print(msg, flush=True)
        log.write(msg + "\n")
        log.flush()
        if res["letter_acc"] > best:
            best = res["letter_acc"]
            torch.save(model.state_dict(), os.path.join(a.outdir, "ar-diac.pt"))
            size = export(model, vocab, os.path.join(a.outdir, "ar-diac.g2p"), cfg)
            if a.int8:
                export(model, vocab, os.path.join(a.outdir, "ar-diac-int8.g2p"), cfg, int8=True)
            print(f"  saved ar-diac.g2p ({size/1e6:.1f} MB)", flush=True)

    for ep in range(a.epochs):
        tot, n = 0.0, 0
        for _ch, ids, yv, ys in make_batches(train, vocab, a.max_len, a.tokens):
            ids, yv, ys = ids.to(dev), yv.to(dev), ys.to(dev)
            lv, ls = model(ids)
            loss = F.cross_entropy(lv.reshape(-1, N_VOW), yv.reshape(-1), ignore_index=-100, label_smoothing=0.05) \
                + F.cross_entropy(ls.reshape(-1, 2), ys.reshape(-1), ignore_index=-100, label_smoothing=0.05)
            opt.zero_grad(set_to_none=True)
            loss.backward()
            nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            opt.step()
            if step < total:
                sched.step()
            step += 1
            tot += loss.item()
            n += 1
            if step % 200 == 0:
                print(f"ep {ep+1} step {step}/{total} loss {tot/n:.4f} lr {sched.get_last_lr()[0]:.2e} "
                      f"{step/(time.time()-t0):.1f} step/s", flush=True)
            if step % a.eval_every == 0:
                do_eval(f"ep {ep+1}")
            if (time.time() - t0) / 3600 > a.hours:
                break
        do_eval(f"END ep {ep+1} loss {tot/max(n,1):.4f}")
        if (time.time() - t0) / 3600 > a.hours:
            break
    print("best", best)


if __name__ == "__main__":
    main()
