# /// script
# requires-python = ">=3.10"
# dependencies = ["torch", "numpy"]
# ///
"""Train the Arabic tagger of the wheel (`ar-msa.g2p`): MSA and the dialects in one file, from rows whose licences allow it (NOTICE).

The network and the file are those of tools/train_ar_film.py (a character encoder; the variety enters every block by FiLM). The rows are those of
tools/ar_msa_data.py (MSA) and tools/ar_dialect_rows.py (dialects):

  t v s        the bare text, the mark after each letter (- a i u F K D o), the shadda
  w p q        optional: the second-best mark and how sure the teacher was of the mark and of the shadda (digits 0-9 for .5 - .99); the target is soft
  c            optional: the reading of ق ج ك ث ذ ظ ض ة و ي (tools/train_ar_film.py CODE), "." = not known
  d g          the variety (a polyg2p code; M = ar) and 1 for surface vowels (the node `gold`)

--init OLD.pt starts from a smaller model of tools/train_ar_msa.py: its blocks are kept and new blocks that change nothing yet are put between them, so
the training goes on from what the old file knows.

usage: uv run tools/train_ar_wheel.py ROWS.jsonl[@K][,MORE.jsonl[@K]] OUTDIR --hours 3 [--init ar-msa.pt] [--layers 14]
  @K repeats a file's rows K times; @0.5 takes half of them in every epoch
"""
from __future__ import annotations

import argparse
import gzip
import json
import math
import os
import random
import sys
import time

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from g2pt_common import write_g2pt  # noqa: E402
from train_ar_film import CI, CODE, CONS, CONS_LEGAL, N_CONS, N_VOW, NI, NODES, SHORT, VI, VOW, FilmTagger, path  # noqa: E402

PAD, UNK, NONE = 0, 1, 255
CONF = np.array([0.5 + d / 18.4 for d in range(10)], dtype=np.float32)
EXTRA = "پڤچگ"
COLS = ("ids", "v", "w", "p", "s", "q", "c")


class Rows:
    """All rows in flat byte arrays (`v` is 255 on a character that is no letter, `c` 255 where the reading is not known)."""

    def __init__(self, spec, vocab):
        texts, col, self.code, self.gold, self.rate = [], [[] for _ in range(6)], [], [], []
        cmap = {k: CI[c] for k, c in CODE.items()}
        for item in spec.split(","):
            p, _, k = item.partition("@")
            for line in (gzip.open if p.endswith(".gz") else open)(p, "rt", encoding="utf8"):
                r = json.loads(line)
                t = r["t"]
                n = len(t)
                texts.append(t)
                for a, key, fill in zip(col, "vwpsqc", ("-", "-", "9", "0", "9", ".")):
                    x = r.get(key)
                    a.append(x if x is not None else fill * n)
                self.code.append(SHORT.get(r.get("d", "M"), r.get("d", "ar")))
                self.gold.append(1 if r.get("g") else 0)
                self.rate.append(float(k or 1))
        self.len = np.array([len(t) for t in texts], dtype=np.int64)
        self.off = np.concatenate([[0], np.cumsum(self.len)])
        self.rate = np.array(self.rate)
        cp = np.frombuffer("".join(texts).encode("utf-32-le"), dtype=np.uint32)
        table = np.zeros(0x110000, dtype=np.uint8) + UNK
        for c, i in vocab.items():
            table[ord(c)] = i
        letter = np.zeros(0x110000, dtype=bool)
        letter[0x621:0x64B] = True
        letter[0x640] = False
        for c in EXTRA:
            letter[ord(c)] = True
        m = np.zeros(128, dtype=np.uint8)
        for c, i in VI.items():
            m[ord(c)] = i
        flat = [np.frombuffer("".join(x).encode("ascii"), dtype=np.uint8) for x in col[:5]]
        self.ids = table[cp]
        self.v = np.where(letter[cp], m[flat[0]], NONE).astype(np.uint8)
        self.w, self.p, self.s, self.q = m[flat[1]], flat[2] - 48, flat[3] - 48, flat[4] - 48
        rc = np.frombuffer("".join(col[5]).encode("utf-32-le"), dtype=np.uint32)
        ct = np.full(0x400, NONE, dtype=np.uint8)
        for k, i in cmap.items():
            ct[ord(k)] = i
        c = ct[np.minimum(rc, 0x3FF)]
        legal = np.zeros((0x700, N_CONS + 1), dtype=bool)
        for ch, cl in CONS_LEGAL.items():
            legal[ord(ch), [CI[x] for x in cl]] = True
        self.c = np.where(legal[np.minimum(cp, 0x6FF), np.minimum(c, N_CONS)], c, NONE).astype(np.uint8)
        # letters whose spelling varies: أ إ as a bare alif, a final ة as ه
        self.alif = {vocab[x] for x in "أإ" if x in vocab}
        self.plain_alif, self.taa, self.ha = vocab["ا"], vocab["ة"], vocab["ه"]

    def batch(self, idx, width, rng=None, bare=0.0):
        out = [np.full((len(idx), width), f, dtype=np.uint8) for f in (0, NONE, 0, 0, 0, 0, NONE)]
        for j, i in enumerate(idx):
            n = min(width, self.len[i])
            a = self.off[i]
            for b, name in zip(out, COLS):
                b[j, :n] = getattr(self, name)[a : a + n]
            if rng is not None and rng.random() < bare * (1.0 if self.code[i] != "ar" else 0.3):
                x = out[0][j, :n]
                for k in self.alif:
                    x[x == k] = self.plain_alif
                if self.code[i] != "ar" and rng.random() < 0.5:
                    t = np.flatnonzero(x == self.taa)
                    c = out[6][j]
                    t = t[(c[t] != CI["t"])]
                    x[t] = self.ha
                    c[t] = NONE
        return [torch.from_numpy(b) for b in out]


def buckets(rows, idx, tokens, max_len, rng):
    """Batches of one width each, in steps of 16: few tensor shapes for the GPU to compile and keep."""
    w = (np.minimum(rows.len[idx], max_len) + 15) // 16 * 16
    out = []
    for k in np.unique(w):
        x = idx[w == k]
        rng.shuffle(x)
        n = max(8, min(1024, tokens // int(k) // 8 * 8))
        out += [(x[a : a + n], int(k)) for a in range(0, len(x), n) if len(x) - a >= n or rng.random() < (len(x) - a) / n or len(x) < n]
    rng.shuffle(out)
    return out


def cond(rows, idx, rng, drop):
    m = torch.zeros(len(idx), len(NODES))
    for j, i in enumerate(idx):
        p = path(rows.code[i])[:2]
        g = rows.gold[i]
        if rng is not None and len(p) == 2:
            x = rng.random()
            if x < drop:
                p = p[:1]
            elif x < 2 * drop:
                g = 0
        for n in p:
            m[j, NI[n]] = 1.0
        if g:
            m[j, NI["gold"]] = 1.0
    return m


def grow(model, old, layers):
    """Load `old` (a state dict with fewer blocks and maybe fewer characters) into `model`; the added blocks start as the identity."""
    have = 1 + max(int(k.split(".")[1]) for k in old if k.startswith("enc."))
    at = {int((i + 0.5) * layers / have): i for i in range(have)}  # new index -> old block
    sd = model.state_dict()
    for k, v in old.items():
        if k.startswith("enc."):
            continue
        if k in sd and sd[k].shape == v.shape:
            sd[k] = v
        elif k in ("emb.weight", "pos.weight"):
            sd[k][: v.shape[0]] = v
    model.load_state_dict(sd)
    if not any(k.startswith("film.") for k in old):
        for f in model.film:
            nn.init.normal_(f.weight, std=0.002)
    for n in range(layers):
        b = model.enc[n]
        if n in at:
            b.load_state_dict({k.split(".", 2)[2]: v for k, v in old.items() if k.startswith(f"enc.{at[n]}.")})
        else:
            for p in (*b.sa.o.parameters(), *b.ff2.parameters()):
                nn.init.zeros_(p)
    print(f"grown from {have} to {layers} blocks", flush=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("outdir")
    ap.add_argument("--hours", type=float, default=3)
    ap.add_argument("--d", type=int, default=256)
    ap.add_argument("--heads", type=int, default=4)
    ap.add_argument("--layers", type=int, default=14)
    ap.add_argument("--ff", type=int, default=768)
    ap.add_argument("--cond", type=int, default=32)
    ap.add_argument("--max-len", type=int, default=192)
    ap.add_argument("--tokens", type=int, default=12288)
    ap.add_argument("--lr", type=float, default=6e-4)
    ap.add_argument("--drop", type=float, default=0.05)
    ap.add_argument("--bare", type=float, default=0.3, help="share of the dialect rows read in casual spelling (a third of it for MSA)")
    ap.add_argument("--init", help="a smaller model of the same width (.pt with its .g2p beside it), or a model of this trainer")
    ap.add_argument("--dev", help="rows that are only scored")
    a = ap.parse_args()
    torch.manual_seed(0)
    rng = np.random.default_rng(0)
    os.makedirs(a.outdir, exist_ok=True)
    dev = "mps" if torch.backends.mps.is_available() else ("cuda" if torch.cuda.is_available() else "cpu")
    if a.init:
        b = open(a.init[:-3] + ".g2p", "rb").read()
        vocab = json.loads(b[8 : 8 + int.from_bytes(b[4:8], "little")])["vocab"]
    else:
        cnt = {}
        for item in a.data.split(","):
            p = item.partition("@")[0]
            for k, line in enumerate((gzip.open if p.endswith(".gz") else open)(p, "rt", encoding="utf8")):
                for ch in json.loads(line)["t"]:
                    cnt[ch] = cnt.get(ch, 0) + 1
        vocab = {c: i + 2 for i, c in enumerate(sorted(c for c, n in cnt.items() if n >= 20))}
    for c in EXTRA:
        vocab.setdefault(c, len(vocab) + 2)
    assert len(vocab) < 250
    rows = Rows(a.data, vocab)
    test = Rows(a.dev, vocab) if a.dev else None
    cfg = dict(d=a.d, heads=a.heads, layers=a.layers, ff=a.ff, max_len=a.max_len, n_vocab=len(vocab) + 2, n_cons=N_CONS, n_vow=N_VOW, cond=a.cond)
    model = FilmTagger(cfg["n_vocab"], a.d, a.heads, a.layers, a.ff, a.max_len, a.drop, a.cond)
    if a.init:
        grow(model, torch.load(a.init, map_location="cpu", weights_only=True), a.layers)
    model = model.to(dev)
    nodes = {n for i in range(len(rows.len)) for n in path(rows.code[i])[:2]} | ({"gold"} if any(rows.gold) else set())
    trained = sorted(nodes, key=NI.get)
    keep = torch.zeros(len(NODES), 1, device=dev)
    keep[[NI[n] for n in trained]] = 1.0
    model.emb_dialect.weight.register_hook(lambda g: g * keep)
    legal = torch.full((len(vocab) + 2, N_CONS), -1e4)
    for ch, cl in CONS_LEGAL.items():
        if ch in vocab:
            legal[vocab[ch], [CI[c] for c in cl]] = 0.0
    legal = legal.to(dev)
    print(f"rows {len(rows.len)} chars {rows.off[-1] / 1e6:.1f}M vocab {len(vocab)} params {sum(p.numel() for p in model.parameters()) / 1e6:.2f}M {dev} {trained}", flush=True)
    opt = torch.optim.AdamW(model.parameters(), lr=a.lr, weight_decay=0.01, betas=(0.9, 0.98))
    conf = torch.from_numpy(CONF).to(dev)
    t0, step, limit, scale = time.time(), 0, a.hours * 3600, 4096.0
    r0 = np.random.default_rng(1)

    @torch.no_grad()
    def score():
        model.eval()
        by = {}
        for ch, w in buckets(test, np.arange(len(test.len)), 8192, a.max_len, np.random.default_rng(0)):
            ids, v, _, _, s, _, c = (x.to(dev) for x in test.batch(ch, w))
            with torch.autocast(dev, dtype=torch.float16):
                lv, ls, lc = model(ids.long(), cond(test, ch, None, 0).to(dev))
            ok = (lv.argmax(-1) == v) & (ls.argmax(-1) == s)
            m = v != NONE
            bad = (m & ~ok).cpu().numpy()
            ml = m.cpu().numpy()
            for j, i in enumerate(ch):
                x = by.setdefault(test.code[i], [0, 0, 0, 0])
                # words: runs of letters
                e = np.concatenate([[0], ml[j].astype(np.int8), [0]])
                d = np.diff(e)
                for q, z in zip(np.flatnonzero(d == 1), np.flatnonzero(d == -1)):
                    x[0] += not bad[j, q:z].any()
                    x[1] += 1
                x[2] += int(bad[j].sum())
                x[3] += int(ml[j].sum())
        model.train()
        return " ".join(f"{k} words {100 * x[0] / x[1]:.2f} letters {100 - 100 * x[2] / x[3]:.2f}" for k, x in sorted(by.items()))

    def save(tag):
        msg = f"{tag} step {step} {(time.time() - t0) / 60:.1f} min " + (score() if test else "")
        torch.save({k: v.half().cpu() for k, v in model.state_dict().items()}, os.path.join(a.outdir, "ar-msa.pt"))
        head = {"magic": "G2PT", "config": cfg, "vocab": vocab, "cons_vocab": CONS, "vow_vocab": VOW, "dialect_nodes": NODES,
                "letter_cons": {ch: [CI[c] for c in cl] for ch, cl in CONS_LEGAL.items()}, "trained_nodes": trained + ["endings"], "tensors": []}
        size = write_g2pt({k: v.float().cpu() for k, v in model.state_dict().items()}, head, os.path.join(a.outdir, "ar-msa.g2p"), int8=True)
        print(msg, f"{size / 1e6:.2f} MB", flush=True)

    done, last, tot, ep = False, t0, 0.0, 0
    while not done:
        ep += 1
        rep = np.floor(rows.rate + r0.random(len(rows.rate))).astype(np.int64)
        for ch, w in buckets(rows, np.repeat(np.arange(len(rows.len)), rep), a.tokens, a.max_len, rng):
            # the learning rate follows the clock: 3 % warm-up, then a cosine to 1 % at the time limit
            x = min(1.0, (time.time() - t0) / limit)
            lr = a.lr * min((step + 1) / 300, 1.0) * (0.01 + 0.99 * 0.5 * (1 + math.cos(math.pi * x)))
            for g in opt.param_groups:
                g["lr"] = lr
            ids, v, w2, p, s, q, c = (y.to(dev) for y in rows.batch(ch, w, rng, a.bare))
            with torch.autocast(dev, dtype=torch.float16):
                lv, ls, lc = model(ids.long(), cond(rows, ch, rng, 0.08).to(dev))
            lv, ls = F.log_softmax(lv.float(), -1), F.log_softmax(ls.float(), -1)
            m = (v != NONE).float()
            v0 = torch.where(v == NONE, torch.zeros_like(v), v).long()
            pv, ps = conf[p.long()], conf[q.long()]
            loss_v = -(pv * lv.gather(-1, v0[..., None])[..., 0] + (1 - pv) * lv.gather(-1, w2.long()[..., None])[..., 0])
            loss_s = -(ps * ls.gather(-1, s.long()[..., None])[..., 0] + (1 - ps) * ls.gather(-1, 1 - s.long()[..., None])[..., 0])
            loss = ((loss_v + loss_s) * m).sum() / m.sum().clamp(min=1)
            mc = (c != NONE).float()
            c0 = torch.where(c == NONE, torch.zeros_like(c), c).long()
            lcl = F.log_softmax(lc.float() + legal[ids.long()], -1).gather(-1, c0[..., None])[..., 0]
            loss = loss - 0.4 * (lcl * mc).sum() / (mc.sum() + 50.0)
            opt.zero_grad(set_to_none=True)
            (loss * scale).backward()
            for g in model.parameters():
                if g.grad is not None:
                    g.grad.div_(scale)
            gn = nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            if torch.isfinite(gn):
                opt.step()
            step += 1
            if step % 200 == 0:
                torch.mps.empty_cache() if dev == "mps" else None
                print(f"ep {ep} step {step} loss {loss.item():.4f} lr {lr:.2e} {200 / (time.time() - last):.2f} step/s {(time.time() - t0) / 60:.1f} min", flush=True)
                last = time.time()
            if step % 2000 == 0:
                save(f"ep {ep}")
            if x >= 1.0:
                done = True
                break
    save("END")


if __name__ == "__main__":
    random.seed(0)
    main()
