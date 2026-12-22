# /// script
# requires-python = ">=3.10"
# dependencies = ["torch", "numpy"]
# ///
"""Train the MSA diacritizer that ships in the wheel (`ar-msa.g2p`) on soft teacher labels.

Rows (tools/ar_msa_data.py): "t" bare text, "v" the mark after each character (- a i u F K D o), "s" shadda,
"w" the second-best mark, "p" / "q" the confidence digits of the mark and of the shadda (0-9 for .5 - .99).
The target of a letter is p on "v" and 1 - p on "w": the small model learns where the teacher was in doubt, which
one hard label per letter hides.

Same network and file as tools/train_ar.py. The header's `trained_nodes` holds "endings": the labels keep the final
vowels of perfect verbs, particles and pronouns and drop case and mood, and src/ar.rs reads them that way.

usage: uv run tools/train_ar_msa.py ROWS.jsonl[,MORE...] OUTDIR [--hours 1.9]
"""
from __future__ import annotations

import argparse
import json
import math
import os
import sys
import time

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from g2pt_common import write_g2pt  # noqa: E402
from train_ar import N_CONS, N_VOW, UNK, VOW, Student  # noqa: E402

CONF = np.array([0.5 + d / 18.4 for d in range(10)], dtype=np.float32)
VI = {c: i for i, c in enumerate(VOW)}


def is_letter(c):
    return "ء" <= c <= "ي"


class Rows:
    """All rows in flat byte arrays: ids, vow, second, conf, shadda, conf (255 in `v` = not a letter)."""

    def __init__(self, paths, vocab=None, limit=None, min_count=20):
        texts, cols = [], [[] for _ in range(5)]
        for path in paths.split(","):
            with open(path, encoding="utf8") as f:
                for line in f:
                    r = json.loads(line)
                    texts.append(r["t"])
                    for c, k in zip(cols, "vwpsq"):
                        c.append(r[k])
                    if limit and len(texts) >= limit:
                        break
        if vocab is None:
            cnt = {}
            for t in texts:
                for ch in t:
                    cnt[ch] = cnt.get(ch, 0) + 1
            vocab = {c: i + 2 for i, c in enumerate(sorted(c for c, n in cnt.items() if n >= min_count))}
            assert len(vocab) < 250, len(vocab)
        self.vocab = vocab
        n = np.array([len(t) for t in texts], dtype=np.int64)
        self.off = np.concatenate([[0], np.cumsum(n)])
        self.len = n
        table = np.zeros(0x110000, dtype=np.uint8) + UNK
        for c, i in vocab.items():
            table[ord(c)] = i
        letter = np.zeros(0x110000, dtype=bool)
        letter[0x621:0x64B] = True
        cp = np.frombuffer("".join(texts).encode("utf-32-le"), dtype=np.uint32)
        self.ids = table[cp]
        m = np.zeros(256, dtype=np.uint8)
        for c, i in VI.items():
            m[ord(c)] = i
        col = lambda k: np.frombuffer("".join(cols[k]).encode("ascii"), dtype=np.uint8)  # noqa: E731
        self.v, self.w = m[col(0)], m[col(1)]
        self.v = np.where(letter[cp], self.v, 255).astype(np.uint8)
        self.p, self.s, self.q = col(2) - 48, col(3) - 48, col(4) - 48

    def batch(self, idx, width):
        out = []
        for a, fill in ((self.ids, 0), (self.v, 255), (self.w, 0), (self.p, 0), (self.s, 0), (self.q, 0)):
            b = np.full((len(idx), width), fill, dtype=np.uint8)
            for j, i in enumerate(idx):
                n = min(width, self.len[i])
                b[j, :n] = a[self.off[i]: self.off[i] + n]
            out.append(torch.from_numpy(b))
        return out


def batches(rows, idx, tokens, max_len, rng):
    """Index chunks of like length, about `tokens` characters each."""
    key = rows.len[idx] + (rng.random(len(idx)) * 8 if rng else 0)
    idx = idx[np.argsort(key, kind="stable")]
    chunks, a = [], 0
    ln = np.minimum(rows.len[idx], max_len)
    while a < len(idx):
        b = a + 1
        w = ln[a]
        while b < len(idx) and max(w, ln[b]) * (b + 1 - a) <= tokens and b - a < 1024:
            w = max(w, ln[b])
            b += 1
        # widths in steps of 4: fewer tensor shapes for the GPU to compile
        chunks.append((idx[a:b], int((w + 3) // 4 * 4)))
        a = b
    if rng:
        rng.shuffle(chunks)
    return chunks


@torch.no_grad()
def evaluate(model, rows, idx, max_len, dev):
    model.eval()
    ok = n = 0
    for ch, w in batches(rows, idx, 16000, max_len, None):
        ids, v, _, _, s, _ = (x.to(dev) for x in rows.batch(ch, w))
        lv, ls = model(ids.long())
        m = v != 255
        ok += int(((lv.argmax(-1) == v) & (ls.argmax(-1) == s) & m).sum())
        n += int(m.sum())
    model.train()
    return ok / max(n, 1)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("outdir")
    ap.add_argument("--hours", type=float, default=1.9)
    ap.add_argument("--d", type=int, default=256)
    ap.add_argument("--heads", type=int, default=4)
    ap.add_argument("--layers", type=int, default=7)
    ap.add_argument("--ff", type=int, default=768)
    ap.add_argument("--max-len", type=int, default=192)
    ap.add_argument("--tokens", type=int, default=16384)
    ap.add_argument("--lr", type=float, default=1e-3)
    ap.add_argument("--drop", type=float, default=0.05)
    ap.add_argument("--heldout", type=int, default=3000)
    ap.add_argument("--limit", type=int, default=None)
    ap.add_argument("--fp16", action="store_true")
    ap.add_argument("--probe", type=int, default=0, help="stop after this many steps (speed test)")
    a = ap.parse_args()
    torch.manual_seed(0)
    rng = np.random.default_rng(0)
    os.makedirs(a.outdir, exist_ok=True)
    dev = "mps" if torch.backends.mps.is_available() else ("cuda" if torch.cuda.is_available() else "cpu")
    rows = Rows(a.data, limit=a.limit)
    perm = rng.permutation(len(rows.len))
    long = perm[rows.len[perm] > 20]
    test = long[: a.heldout]
    train = np.setdiff1d(perm, test)
    cfg = dict(d=a.d, heads=a.heads, layers=a.layers, ff=a.ff, max_len=a.max_len, n_vocab=len(rows.vocab) + 2,
               n_cons=N_CONS, n_vow=N_VOW)
    model = Student(cfg["n_vocab"], a.d, a.heads, a.layers, a.ff, a.max_len, a.drop).to(dev)
    print(f"train {len(train)} test {len(test)} chars {rows.off[-1]} vocab {len(rows.vocab)} "
          f"params {sum(p.numel() for p in model.parameters())/1e6:.2f}M {dev} {cfg}", flush=True)
    opt = torch.optim.AdamW(model.parameters(), lr=a.lr, weight_decay=0.01, betas=(0.9, 0.98))
    conf = torch.from_numpy(CONF).to(dev)
    log = open(os.path.join(a.outdir, "train.log"), "a")
    t0, step, ep = time.time(), 0, 0
    limit = a.hours * 3600
    scale = 4096.0 if a.fp16 else 1.0

    def save(tag):
        acc = evaluate(model, rows, test, a.max_len, dev)
        torch.save(model.state_dict(), os.path.join(a.outdir, "ar-msa.pt"))
        head = {"magic": "G2PT", "config": cfg, "vocab": rows.vocab, "cons_vocab": ["-"], "vow_vocab": VOW, "letter_cons": {},
                "trained_nodes": ["msa", "endings"], "tensors": []}
        size = write_g2pt(model.state_dict(), head, os.path.join(a.outdir, "ar-msa.g2p"), int8=True)
        msg = f"{tag} step {step} letter_acc {acc:.4f} {size/1e6:.2f} MB {(time.time()-t0)/60:.1f} min"
        print(msg, flush=True)
        log.write(msg + "\n")
        log.flush()

    done, tot, k = False, 0.0, 0
    last = t0
    while not done:
        ep += 1
        for ch, w in batches(rows, train, a.tokens, a.max_len, rng):
            # the learning rate follows the clock: 4 % warm-up, then a cosine to 1 % at the time limit
            x = min(1.0, (time.time() - t0) / limit)
            lr = a.lr * (x / 0.04 if x < 0.04 else 0.01 + 0.99 * 0.5 * (1 + math.cos(math.pi * (x - 0.04) / 0.96)))
            for g in opt.param_groups:
                g["lr"] = max(lr, a.lr * 0.02)
            ids, v, w2, p, s, q = (y.to(dev) for y in rows.batch(ch, w))
            with torch.autocast(dev, dtype=torch.float16, enabled=a.fp16):
                lv, ls = model(ids.long())
            lv, ls = F.log_softmax(lv.float(), -1), F.log_softmax(ls.float(), -1)
            m = (v != 255).float()
            v = torch.where(v == 255, torch.zeros_like(v), v)
            pv, ps = conf[p.long()], conf[q.long()]
            loss_v = -(pv * lv.gather(-1, v.long()[..., None])[..., 0] + (1 - pv) * lv.gather(-1, w2.long()[..., None])[..., 0])
            loss_s = -(ps * ls.gather(-1, s.long()[..., None])[..., 0] + (1 - ps) * ls.gather(-1, 1 - s.long()[..., None])[..., 0])
            loss = ((loss_v + loss_s) * m).sum() / m.sum().clamp(min=1)
            opt.zero_grad(set_to_none=True)
            # fixed loss scale: the gradients of a mean over 16k letters are below what fp16 holds
            (loss * scale).backward()
            for g in model.parameters():
                if g.grad is not None:
                    g.grad.div_(scale)
            gn = nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            if a.fp16 and not torch.isfinite(gn):
                continue
            opt.step()
            step += 1
            k += 1
            if step % 100 == 0:
                tot = loss.item()
                print(f"ep {ep} step {step} loss {tot:.4f} lr {lr:.2e} {100/(time.time()-last):.2f} step/s "
                      f"{(time.time()-t0)/60:.1f} min", flush=True)
                last = time.time()
            if step % 4000 == 0:
                save(f"ep {ep}")
            if x >= 1.0 or a.probe and step >= a.probe:
                done = True
                break
    save("END")


if __name__ == "__main__":
    main()
