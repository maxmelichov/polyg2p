"""Letter-to-sound model for the words a pronunciation lexicon does not have (da.g2p, sv.g2p; the network is the one of tools/train_g2p.py).

    P="uv run --no-project --with torch --with numpy python tools/train_lex_g2p.py"
    $P WORDS.tsv big --chars --d 256 --dec 3 --ff 1024 --drop 0.1 --lr 0.001 --epochs 25      a large model, the teacher
    $P WORDS.tsv small --teacher big --links s,e                                              the one that ships: small.g2p

WORDS.tsv is word<TAB>IPA. One word in a hundred is kept back and chooses the epoch. With a teacher, 300,000 made-up words (two listed words joined, with the
linking letters of the language; a listed stem with the ending of another word) are added with the teacher's reading. Test words, and for the
strict split their relatives, have to be out of WORDS.tsv, the teacher's too (docs/results/da.md). The output is packed to 8 bits."""
import argparse
import collections
import math
import os
import random
import re
import subprocess
import sys
import time

import torch
import torch.nn as nn
import torch.nn.functional as F

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from train_g2p import BOS, EOS, G2P, PAD, evaluate, export, greedy, load  # noqa: E402

MAX_IN, MAX_OUT = 48, 72
# a vowel with its stress, length, stød and r-vowel is one sign of the output: fewer steps a word
SIGN = re.compile("[ˈˌ]?[aeiouyæøœɶɛɑɒʌɔəɐɪʏʊʉɵ]\u032f?ː?ˀ?(?:ɐ\u032f)?ˀ?|tɕ|sx|[^ˈˌ]ː?ˀ?|.")


def network(cfg):
    m = G2P(cfg["n_in"], cfg["n_out"], cfg["d"], cfg["heads"], cfg["layers"], cfg["ff"], cfg["max_in"], cfg["max_out"])
    m.dec = nn.ModuleList([m.dec[k] if k < len(m.dec) else type(m.dec[0])(cfg["d"], cfg["heads"], cfg["ff"], cross=True) for k in range(cfg["dec_layers"])])
    return m


def read(path, words, dev):
    """The readings of `words` by a saved model."""
    sd, cfg, si, to = torch.load(path, map_location=dev)
    m = network(cfg).to(dev)
    m.load_state_dict(sd)
    m.eval()
    out, order = {}, sorted(words, key=len)
    for i in range(0, len(order), 256):
        ws = order[i:i + 256]
        s = torch.zeros(len(ws), min(cfg["max_in"], math.ceil(len(ws[-1]) / 6) * 6), dtype=torch.long)
        for j, w in enumerate(ws):
            s[j, :len(w)] = torch.tensor([si.get(c, 3) for c in w])
        for w, r in zip(ws, greedy(m, s.to(dev)).tolist()):
            out[w] = "".join(to[t] for t in (r[:r.index(EOS)] if EOS in r else []) if t > 2)
    return out


def made_up(rows, n, links):
    """Words the list does not have, from words it has."""
    have = {w for w, _ in rows}
    parts = [w for w, _ in rows if 3 <= len(w) <= 10]
    known, ends, out = set(parts), collections.Counter(), set()
    for w in parts:
        for i in range(3, len(w)):
            if w[:i] in known and len(w) - i <= 4:
                ends[w[i:]] += 1
    ends, weights = zip(*ends.most_common(40))
    links = [""] * 4 + links.split(",")
    while len(out) < n:
        w = random.choice(parts)
        w += random.choice(links) + random.choice(parts) if random.random() < 0.55 else random.choices(ends, weights)[0]
        if len(w) < 30 and w not in have:
            out.add(w)
    return sorted(out)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("words")
    ap.add_argument("out")
    ap.add_argument("--teacher")
    ap.add_argument("--chars", action="store_true", help="one sign per character")
    for k, v in dict(links="s", extra=300000, epochs=20, d=128, layers=3, dec=1, ff=512, drop=0.05, bs=512, lr=2e-3).items():
        ap.add_argument("--" + k, type=type(v), default=v)
    a = ap.parse_args()
    random.seed(0)
    torch.manual_seed(0)
    dev = "mps" if torch.backends.mps.is_available() else "cuda" if torch.cuda.is_available() else "cpu"
    rows = load(a.words)
    random.shuffle(rows)
    n = len(rows) // 100
    val, train = rows[:n], rows[n:]
    si = {c: i + 4 for i, c in enumerate(sorted({c for w, _ in rows for c in w}))}
    if a.teacher:
        extra = read(a.teacher + ".pt", made_up(train, a.extra, a.links), dev)
        train = train + [(w, p) for w, p in extra.items() if p.count("ˈ") == 1 and len(p) < 70]
    count = collections.Counter(x for _, p in train for x in SIGN.findall(p))
    keep = set() if a.chars else {x for x, c in count.items() if c >= 20}
    signs = lambda p: [y for x in SIGN.findall(p) for y in ([x] if x in keep else x)]  # noqa: E731
    to = ["<pad>", "<bos>", "<eos>"] + sorted(keep | {c for _, p in train for c in p})
    ti = {c: i for i, c in enumerate(to)}
    data = [([si[c] for c in w], [BOS] + [ti[x] for x in signs(p)] + [EOS]) for w, p in train]
    data = [x for x in data if len(x[0]) <= MAX_IN and len(x[1]) <= MAX_OUT]
    cfg = dict(d=a.d, heads=4, layers=a.layers, dec_layers=a.dec, ff=a.ff, max_in=MAX_IN, max_out=MAX_OUT, n_in=len(si) + 4, n_out=len(to))
    m = network(cfg).to(dev)
    for x in m.modules():
        if isinstance(x, nn.Dropout):
            x.p = a.drop
    print(f"{len(data)} words, {len(to)} signs, {sum(p.numel() for p in m.parameters()) / 1e6:.2f} M parameters, {dev}", flush=True)
    opt = torch.optim.AdamW(m.parameters(), lr=a.lr, weight_decay=0.01)
    sch = torch.optim.lr_scheduler.OneCycleLR(opt, max_lr=a.lr, total_steps=math.ceil(len(data) / a.bs) * a.epochs + 1, pct_start=0.08)
    t0, best = time.time(), -1
    for ep in range(a.epochs):
        m.train()
        order = sorted(range(len(data)), key=lambda i: len(data[i][0]) + random.random() * 2)
        groups = [order[i:i + a.bs] for i in range(0, len(order), a.bs)]
        random.shuffle(groups)
        for g in groups:
            # lengths in steps of 6 and 8: MPS compiles a graph for every shape
            s = torch.zeros(len(g), min(MAX_IN, math.ceil(max(len(data[i][0]) for i in g) / 6) * 6), dtype=torch.long)
            t = torch.zeros(len(g), min(MAX_OUT, math.ceil(max(len(data[i][1]) for i in g) / 8) * 8), dtype=torch.long)
            for j, i in enumerate(g):
                x, y = data[i]
                s[j, :len(x)], t[j, :len(y)] = torch.tensor(x), torch.tensor(y)
            s, t = s.to(dev), t.to(dev)
            lo = m(s, t[:, :-1])
            loss = F.cross_entropy(lo.reshape(-1, lo.size(-1)), t[:, 1:].reshape(-1), ignore_index=PAD, label_smoothing=0.05)
            opt.zero_grad()
            loss.backward()
            nn.utils.clip_grad_norm_(m.parameters(), 1.0)
            opt.step()
            sch.step()
        acc = evaluate(m, val, si, ti, to)
        print(f"epoch {ep + 1} right {acc:.4f} {(time.time() - t0) / 60:.1f} min", flush=True)
        if acc >= best:
            best = acc
            export(m, si, to, a.out + ".f32", cfg)
            torch.save((m.state_dict(), cfg, si, to), a.out + ".pt")
    subprocess.run([sys.executable, os.path.join(HERE, "pack_g2p.py"), a.out + ".f32", a.out + ".g2p"], check=True)


if __name__ == "__main__":
    main()
