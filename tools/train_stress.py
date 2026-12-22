"""Character-level stress tagger (`src/stress.rs`): the encoder trunk of `src/tagger.rs` over the letters of one word.

usage: train_stress.py TRAIN.tsv OUT.g2p [--dev DEV.tsv] [--epochs 24] [--d 128] [--layers 4] [--ff 256]

Input lines: `word <TAB> candidates <TAB> target <TAB> class <TAB> extra`
  candidates  letter positions of the syllable nuclei, comma-separated
  target      index of the stressed one
  class       0 or 1 (Lithuanian: stressed vowel long / short)
  extra       optional `pos:bit` pairs for the third output (Lithuanian: the letter `o` at pos is short)
The model has one logit per letter and class; the stressed syllable is the candidate with the largest logit.
Run with the project's torch environment; the output is an int8 G2PT file (`tools/g2pt_common.py`).
"""
import argparse
import random
import time

import torch
import torch.nn as nn
import torch.nn.functional as F

from g2pt_common import Block, write_g2pt


class Net(nn.Module):
    def __init__(self, vocab, d, heads, layers, ff, max_len, out, drop):
        super().__init__()
        self.emb = nn.Embedding(vocab, d, padding_idx=0)
        self.pos = nn.Embedding(max_len, d)
        self.enc = nn.ModuleList([Block(d, heads, ff, drop) for _ in range(layers)])
        self.norm = nn.LayerNorm(d)
        self.out = nn.Linear(d, out)

    def forward(self, x):
        pad = x == 0
        h = self.emb(x) + self.pos.weight[: x.shape[1]][None]
        for b in self.enc:
            h = b(h, pad)
        return self.out(self.norm(h))


def rows(path):
    r = []
    for line in open(path, encoding="utf8"):
        f = line.rstrip("\n").split("\t")
        extra = [tuple(map(int, e.split(":"))) for e in f[4].split(",")] if len(f) > 4 and f[4] else []
        r.append((f[0], [int(x) for x in f[1].split(",")], int(f[2]), int(f[3]), extra))
    return r


def batch(b, vocab, max_len, dev):
    n = min(max(len(w[0]) for w in b), max_len)
    x = torch.zeros(len(b), n, dtype=torch.long)
    cand = torch.zeros(len(b), n, dtype=torch.bool)
    tgt = torch.zeros(len(b), dtype=torch.long)
    ex = torch.full((len(b), n), -1.0)
    for i, (w, c, t, k, e) in enumerate(b):
        for j, ch in enumerate(w[:n]):
            x[i, j] = vocab.get(ch, 1)
        for p in c:
            if p < n:
                cand[i, p] = True
        tgt[i] = min(c[t], n - 1) * 2 + k
        for p, v in e:
            if p < n:
                ex[i, p] = v
    return x.to(dev), cand.to(dev), tgt.to(dev), ex.to(dev)


def logits(m, x, cand):
    o = m(x)
    s = o[..., :2].masked_fill(~cand[..., None], -1e4).flatten(1)
    return s, o[..., 2] if o.shape[-1] > 2 else None


def score(m, data, vocab, max_len, dev):
    m.eval()
    ok = okc = n = eo = en = 0
    with torch.no_grad():
        for i in range(0, len(data), 2048):
            x, c, t, e = batch(data[i : i + 2048], vocab, max_len, dev)
            s, o = logits(m, x, c)
            p = s.argmax(1)
            ok += (p // 2 == t // 2).sum().item()
            okc += (p == t).sum().item()
            n += len(t)
            if o is not None:
                k = e >= 0
                eo += (((o > 0).float() == e) & k).sum().item()
                en += k.sum().item()
    m.train()
    return ok / n, okc / n, eo / max(en, 1)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("train")
    ap.add_argument("out")
    ap.add_argument("--dev")
    ap.add_argument("--epochs", type=int, default=24)
    ap.add_argument("--d", type=int, default=128)
    ap.add_argument("--heads", type=int, default=4)
    ap.add_argument("--layers", type=int, default=4)
    ap.add_argument("--ff", type=int, default=256)
    ap.add_argument("--drop", type=float, default=0.1)
    ap.add_argument("--batch", type=int, default=512)
    ap.add_argument("--lr", type=float, default=2e-3)
    ap.add_argument("--max-len", type=int, default=32)
    a = ap.parse_args()
    random.seed(1)
    torch.manual_seed(1)
    dev = "mps" if torch.backends.mps.is_available() else "cuda" if torch.cuda.is_available() else "cpu"
    tr = rows(a.train)
    dv = rows(a.dev) if a.dev else []
    vocab = {"<pad>": 0, "<unk>": 1}
    for ch in sorted({c for r in tr for c in r[0]}):
        vocab[ch] = len(vocab)
    extra = any(r[4] for r in tr)
    m = Net(len(vocab), a.d, a.heads, a.layers, a.ff, a.max_len, 3 if extra else 2, a.drop).to(dev)
    opt = torch.optim.AdamW(m.parameters(), lr=a.lr, weight_decay=0.01)
    steps = a.epochs * (len(tr) // a.batch + 1)
    sched = torch.optim.lr_scheduler.OneCycleLR(opt, a.lr, total_steps=steps, pct_start=0.08)
    print(len(tr), "train", len(dv), "dev", sum(p.numel() for p in m.parameters()), "params", dev, flush=True)
    t0 = time.time()
    for ep in range(a.epochs):
        random.shuffle(tr)
        # batches of similar length: sort inside chunks
        idx = list(range(0, len(tr), a.batch * 50))
        tot = k = 0
        for c0 in idx:
            chunk = sorted(tr[c0 : c0 + a.batch * 50], key=lambda r: len(r[0]))
            bs = [chunk[i : i + a.batch] for i in range(0, len(chunk), a.batch)]
            random.shuffle(bs)
            for b in bs:
                x, c, t, e = batch(b, vocab, a.max_len, dev)
                s, o = logits(m, x, c)
                loss = F.cross_entropy(s, t)
                if o is not None:
                    kx = e >= 0
                    if kx.any():
                        loss = loss + 0.3 * F.binary_cross_entropy_with_logits(o[kx], e[kx])
                opt.zero_grad()
                loss.backward()
                nn.utils.clip_grad_norm_(m.parameters(), 1.0)
                opt.step()
                sched.step()
                tot += loss.item()
                k += 1
        msg = f"epoch {ep + 1} loss {tot / k:.4f} {time.time() - t0:.0f}s"
        if dv and (ep % 3 == 2 or ep + 1 == a.epochs):
            msg += " dev stress %.4f stress+class %.4f extra %.4f" % score(m, dv, vocab, a.max_len, dev)
        print(msg, flush=True)
    header = {"kind": "stress", "config": {"d": a.d, "heads": a.heads, "layers": a.layers, "ff": a.ff, "max_len": a.max_len},
              "vocab": {c: i for c, i in vocab.items() if len(c) == 1}, "tensors": []}
    print(write_g2pt(m.state_dict(), header, a.out, int8=True), "bytes")


if __name__ == "__main__":
    main()
