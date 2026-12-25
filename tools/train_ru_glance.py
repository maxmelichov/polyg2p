#!/usr/bin/env python3
"""Train data/ru-glance.g2p, the first look at Russian homographs and ё (src/ru_glance.rs): it repeats the answers of ru-ctx.g2p.

    target/release/ru_ctx_dump DATA_DIR < sentences.txt > sentences.rows       (answers of the large model)
    train_ru_glance.py split SENTENCES.txt OUT_PREFIX [--not FILE ...]          -> .train.txt .dev.txt .unseen.txt
    train_ru_glance.py train OUT.g2p --train ROWS ... --dev ROWS ... [--agree 0.995]
    train_ru_glance.py crop SENTENCES.txt OUT.txt [--not FILE ...]              (parts of long sentences as short ones)

split    by the sha256 of the sentence without case, ё and punctuation, so two spellings of a sentence never part; a sentence of
         a --not file is left out.
train    cross entropy with the large model's answer, half as it decides and half as it weighs. Every twelfth sentence is kept
         out of training; on it the odds of a wrong answer are fitted (word, length of the sentence, lead of the best answer).
         The --dev rows then set how small the odds must be for an answer: for every length of the sentence the demand
         that spares the large model most while --agree of the answers in every file are the large model's (`demands`). Give
         files of different kinds of text.

The shipped file is one run with the defaults on 2.7 million answers: Tatoeba, its sentences with ё once more with every ё written
е, and Wikinews, whole and cropped. They were computed on a GPU from whole lines of up to 320 characters; ru_ctx_dump cuts a line
of several sentences from 120 characters on. The demands were fitted last, on 53,000 answers for Tatoeba, 45,000 for Wikinews and
12,000 for Common Voice.
"""
import argparse
import collections
import hashlib
import math
import os
import random
import re
import sys
import time

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from g2pt_common import Block, write_g2pt  # noqa: E402
from ru_distill import fold  # noqa: E402

REACH, WIDTH = 10, 32  # words seen on each side, width of the tables
SPANS = (6, 8, 11, 15, 20, 28, 40)
FORMS = 4  # answers per question
NONE = -1e4


# --- as in src/ru_glance.rs ---------------------------------------------------------------------------------------------------------
def slot(kind, s, rows, memo={}):
    h = memo.get((kind, s))
    if h is None:
        h = 0xCBF29CE484222325
        for b in bytes([kind]) + s.encode():
            h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
        h = memo[kind, s] = (h * 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
    return h >> (64 - rows.bit_length() + 1)


def traits(w):
    return (1, w[-3:]), (2, w[-2:]), (3, w[:4])


def piece(words, i):
    if len(words) <= 20:
        return slice(0, len(words))
    ends = [k for k, w in enumerate(words) if w[0] in "!?…" or w[0] == "." and k and len(words[k - 1]) > 3]
    return slice(max((k + 1 for k in ends if k < i), default=0), min((k + 1 for k in ends if k >= i), default=len(words)))


def span(words):
    return sum(words > n for n in SPANS)


# --- rows of ru_ctx_dump ------------------------------------------------------------------------------------------------------------
def read(files, a):
    """x [q, 21, 4] rows of the tables, there [q, 21], y [q, 4, 2] rows of the answers, m [q, 4] margins, sentence, word, span, place
    [q, 4] of the stress, or 0 and 1 for е and ё, letters of the sentence"""
    x, there, y, m, sent, word, spans, place, letters, n = [], [], [], [], [], [], [], [], [], 0
    done = []

    def pack():  # (lists of numbers take ten times the room)
        done.append((np.array(x, np.int16), np.array(there), np.array(y, np.int16), np.array(m, np.float32), np.array(sent), np.array(word), np.array(spans),
                     np.array(place, np.int8), np.array(letters)))
        for v in (x, there, y, m, sent, word, spans, place, letters):
            v.clear()

    for f in files:
        for line in open(f, encoding="utf8"):
            text, questions = line.rstrip("\n").split("\t")
            whole = text.split(" ")
            n += 1
            table = [(slot(0, t, a.words), *(slot(k, s, a.parts) for k, s in traits(t))) for t in whole]
            for q in questions.split(" "):
                i, kind, margins = q.split(":")
                own = piece(whole, int(i))
                w, seen, i = whole[own], table[own], int(i) - own.start
                c = [(100, 0.0), (101, float(margins))] if kind == "y" else [(int(p), float(v)) for p, v in (z.split("=") for z in margins.split(","))]
                if len(c) < 2:
                    continue
                c = c[:FORMS]
                around = range(i - REACH, i + REACH + 1)
                x.append([seen[k] if 0 <= k < len(w) else (0, 0, 0, 0) for k in around])
                there.append([0 <= k < len(w) for k in around])
                ends = [(slot(4, f"{w[i]}{p}", a.forms), slot(5, f"{w[i][-3:]}{len(w[i]) - p if p < 100 else p}", a.forms)) for p, _ in c]
                y.append(ends + [(0, 0)] * (FORMS - len(c)))
                m.append([v for _, v in c] + [NONE] * (FORMS - len(c)))
                sent.append(n)
                word.append(f"{w[i]}:{kind}")
                spans.append(span(len(w)))
                place.append([p % 100 for p, _ in c] + [-2] * (FORMS - len(c)))
                letters.append(len(" ".join(w)))
            if len(x) > 100_000:
                pack()
    if x:
        pack()
    v = [np.concatenate(v) for v in zip(*done)]
    return dict(zip(("x", "there", "y", "m", "sent", "word", "span", "place", "letters"), [torch.from_numpy(t) for t in v[:4]] + v[4:]))


def part(d, keep):
    k = torch.from_numpy(np.nonzero(keep)[0])
    return {n: v[k] if torch.is_tensor(v) else v[keep] for n, v in d.items()}


class Net(nn.Module):
    """The names are those of the file."""

    def __init__(self, a):
        super().__init__()
        d = self.d = a.d
        self.heads = a.heads
        self.word, self.part, self.form = nn.Embedding(a.words, WIDTH), nn.Embedding(a.parts, WIDTH), nn.Embedding(a.forms, WIDTH)
        for t in (self.word, self.part, self.form):
            nn.init.normal_(t.weight, std=0.15)
        self.bias = nn.Embedding(a.forms, 1)
        nn.init.zeros_(self.bias.weight)
        self.up, self.down = nn.Linear(WIDTH, d), nn.Linear(d, WIDTH)
        self.place = nn.Embedding(2 * REACH + 1, d)
        nn.init.normal_(self.place.weight, std=0.02)
        self.enc = nn.ModuleList([Block(d, a.heads, a.ff, 0.1) for _ in range(a.layers)])
        self.norm = nn.LayerNorm(d)

    def forward(self, x, there, y):
        used = there.any(0).nonzero()[:, 0]
        lo, hi = used.min().item(), used.max().item() + 1
        x, there, y = x[:, lo:hi].long(), there[:, lo:hi], y.long()
        e = self.word(x[..., 0])
        if self.training:  # a word not known: its parts must do
            e = e * (torch.rand_like(e[..., :1]) > 0.15)
        h = self.up(e + self.part(x[..., 1:]).sum(2)) + self.place.weight[lo:hi]
        for b in self.enc[:-1]:
            h = b(h, ~there)
        h = self.last(self.enc[-1], h, there, REACH - lo)
        z = self.down(self.norm(h))
        return (self.form(y).sum(2) * z[:, None]).sum(-1) + self.bias(y).sum((2, 3))

    def last(self, b, x, there, i):
        """Block `b` for the word asked for only."""
        n, d = x.size(0), self.d
        heads = lambda t: t.view(n, -1, self.heads, d // self.heads).transpose(1, 2)  # noqa: E731
        h = b.ln1(x)
        att = heads(b.sa.q(h[:, i:i + 1])) @ heads(b.sa.k(h)).transpose(-1, -2) / math.sqrt(d // self.heads)
        att = att.masked_fill(~there[:, None, None], float("-inf")).softmax(-1)
        x = x[:, i] + b.drop(b.sa.o((att @ heads(b.sa.v(h))).transpose(1, 2).reshape(n, d)))
        return x + b.drop(b.ff2(F.relu(b.ff1(b.ln3(x)))))


def leads(net, d):
    """lead of the best answer over the second, is it the large model's"""
    net.eval()
    to = net.place.weight.device
    with torch.no_grad():
        z = torch.cat([net(*(d[n][k:k + 2000].to(to) for n in ("x", "there", "y"))).cpu() for k in range(0, len(d["x"]), 2000)])
    top = z.masked_fill(d["m"] <= NONE, NONE).topk(2, 1)
    return (top.values[:, 0] - top.values[:, 1]).numpy().astype(float), (top.indices[:, 0] == d["m"].argmax(1)).numpy()


class Doubt:
    """log odds of a wrong answer = base + shift of the word + shift of the length - slope * lead, by maximum likelihood; the shifts
    are held near 0 by a normal prior."""

    def __init__(self, lead, wrong, word, spans):
        names, at = np.unique(word, return_inverse=True)
        self.slope, self.base, w, s = 0.7, 0.0, np.zeros(len(names)), np.zeros(len(SPANS) + 1)
        for _ in range(60):
            def error():
                p = 1 / (1 + np.exp(-(self.base + w[at] + s[spans] - self.slope * lead)))
                return p - wrong, p * (1 - p)
            e, c = error()
            step = np.linalg.solve([[(c * lead * lead).sum() + 1e-6, -(c * lead).sum()], [-(c * lead).sum(), c.sum() + 1e-6]], [-(e * lead).sum(), e.sum()])
            self.slope -= np.clip(step[0], -0.3, 0.3)
            self.base -= np.clip(step[1], -0.5, 0.5)
            for v, k in ((w, at), (s, spans)):
                e, c = error()
                v -= np.clip((np.bincount(k, e, len(v)) + v) / (np.bincount(k, c, len(v)) + 1), -1, 1)
        # what the file holds: one decimal, and no word seen less than three times
        often = np.bincount(at) >= 3
        self.words = {n: round(float(v), 1) for n, v, o in zip(names, w, often) if o}
        self.slope, self.base, self.spans = round(self.slope, 4), round(self.base, 4), [round(float(v), 3) for v in s]

    OTHER = 1.0

    def sure(self, lead, word, spans):
        """minus the log odds of a wrong answer"""
        return self.slope * lead - self.base - np.array(self.spans)[spans] - np.array([self.words.get(w, self.OTHER) for w in word])


def constant(files):
    """Words that the large model reads one way in 99.8 % of 300 sentences and more -> that way: the place of the stress, or 0 for е
    and 1 for ё."""
    count = collections.defaultdict(collections.Counter)
    for f in files:
        for line in open(f, encoding="utf8"):
            text, questions = line.rstrip("\n").split("\t")
            w = text.split(" ")
            for q in questions.split(" "):
                i, kind, margins = q.split(":")
                if kind == "y":
                    count[f"{w[int(i)]}:y"][int(float(margins) > 0)] += 1
                elif "," in margins:
                    p = max((z.split("=") for z in margins.split(",")), key=lambda z: float(z[1]))[0]
                    count[f"{w[int(i)]}:s"][int(p)] += 1
    top = {w: (*c.most_common(1)[0], c.total()) for w, c in count.items()}
    return {w: p for w, (p, k, n) in sorted(top.items()) if n >= 300 and k >= 0.998 * n}


def reads(d, always):
    """Is the constant reading of a word the large model's here?"""
    return d["place"][np.arange(len(d["word"])), d["m"].argmax(1).numpy()] == np.array([always.get(w, -1) for w in d["word"]])


def demands(files, agree):
    """The least `sure` of an answer for every length of the sentence: as many letters as possible are spared the large model while
    `agree` of the answers in every file are right, two standard errors on the safe side, and no length asks for less than a
    shorter one. Found by trying small changes, in steps of a tenth."""
    first, last, lengths = 20, 100, len(SPANS) + 1
    table = []  # for a file, a length and a demand: answers, wrong ones, share of the letters spared
    for sure, right, spans, letters in files:
        t = np.zeros((lengths, last + 1, 3))
        for n in range(lengths):
            for k in range(first, last + 1):
                said = (spans == n) & (sure >= k / 10)
                t[n, k] = said.sum(), (~right[said]).sum(), letters[said].sum() / letters.sum()
        table.append(t)
    def spared(cuts):
        """None if a file does not hold `agree`"""
        sums = [t[range(lengths), cuts].sum(0) for t in table]
        if all(wrong + 2 * math.sqrt(wrong) <= (1 - agree) * said for said, wrong, _ in sums):
            return sum(share for *_, share in sums)

    rng = np.random.default_rng(0)
    now = best = [last] * lengths
    for _ in range(40_000):
        new = np.array(now)
        for n in rng.integers(lengths, size=2):
            new[n] += rng.integers(-5, 6)
        new = np.maximum.accumulate(new.clip(first, last)).tolist()
        more = spared(new)
        # (now and then a step back, to leave a corner)
        if more is not None and more >= spared(now) - 0.01 * (rng.random() < 0.02):
            now = new
            if more > spared(best):
                best = new
    return [k / 10 for k in best]


def train(a):
    torch.manual_seed(a.seed)
    torch.set_num_threads(a.threads)
    rows = read(a.train, a)
    held = rows["sent"] % 12 == 0
    held, rows = part(rows, held), part(rows, ~held)
    net, n = Net(a).to(a.device), len(rows["x"])
    print(f"{n} questions, {sum(p.numel() for p in net.parameters())} weights", flush=True)
    steps = a.epochs * (n // a.batch)
    opt = torch.optim.AdamW(net.parameters(), a.rate, weight_decay=0.02)
    plan = torch.optim.lr_scheduler.OneCycleLR(opt, a.rate, total_steps=steps + 1, pct_start=0.1)
    count, start = rows["there"].sum(1), time.time()
    for epoch in range(a.epochs):
        net.train()
        order, batches = torch.randperm(n), []
        for some in order.split(a.batch * 64):  # sentences of about one length together
            batches += [b for b in some[torch.argsort(count[some], stable=True)].split(a.batch) if len(b) == a.batch]
        for k in torch.randperm(len(batches))[: steps // a.epochs].tolist():
            b = batches[k]
            x, there, y, m = (rows[n][b].to(a.device) for n in ("x", "there", "y", "m"))
            z = net(x, there, y).masked_fill(m <= NONE, NONE)
            want = 0.5 * F.softmax(m, 1) + 0.5 * F.one_hot(m.argmax(1), FORMS)
            loss = -(want * F.log_softmax(z, 1).clamp(min=-50)).sum(1).mean()
            opt.zero_grad()
            loss.backward()
            nn.utils.clip_grad_norm_(net.parameters(), 1.0)
            opt.step()
            plan.step()
        print(f"epoch {epoch} {time.time() - start:.0f} s, held out: {leads(net, held)[1].mean():.4f} agree", flush=True)
    lead, right = leads(net, held)
    doubt = Doubt(lead, 1.0 - right, held["word"], held["span"])
    always, found = constant(a.train), []
    for f in a.dev:
        d = read([f], a)
        lead, right = leads(net, d)
        fixed = np.array([w in always for w in d["word"]])
        sure = np.where(fixed, 99.0, doubt.sure(lead, d["word"], d["span"]))
        found.append((f, d, sure, np.where(fixed, reads(d, always), right).astype(bool)))
    cuts = demands([(sure, right, d["span"], d["letters"]) for _, d, sure, right in found], a.agree)
    for f, d, sure, right in found:
        said = sure >= np.array(cuts)[d["span"]]
        unsure = len(set(d["sent"][~said])) / len(set(d["sent"]))
        print(f"{f}: {right.mean():.4f} agree; {said.mean():.3f} of the questions answered, {right[said].mean():.4f} of them agree; {1 - unsure:.3f} of the sentences")
    sd = net.cpu().state_dict()
    sd["bias.weight"] = sd["bias.weight"][:, 0]
    sd["pos.weight"] = torch.zeros(1, a.d)  # the encoder's own places are not used
    config = {"d": a.d, "heads": a.heads, "layers": a.layers, "ff": a.ff, "reach": REACH}
    header = {"magic": "G2PT", "config": config, "slope": doubt.slope, "base": doubt.base, "spans": doubt.spans, "words": doubt.words,
              "other": doubt.OTHER, "cuts": cuts, "always": always, "tensors": []}
    print(write_g2pt(sd, header, a.out, int8=True), "bytes, answers from", cuts)


# --- sentences ----------------------------------------------------------------------------------------------------------------------
def lines(path):
    with open(path, encoding="utf8") as f:
        return [line.strip() for line in f]


def split(a):
    seen, out = {fold(s) for f in a.without for s in lines(f)}, {"train": [], "dev": [], "unseen": []}
    for s in lines(a.text):
        k = fold(s)
        if k and k not in seen and len(s) <= 400:
            seen.add(k)
            h = int(hashlib.sha256(k.encode()).hexdigest()[:12], 16)
            out["train" if h % 100 < 84 else "dev" if h % 100 < 92 else "unseen"].append((h // 100, s))
    for name, rows in out.items():
        with open(f"{a.out}.{name}.txt", "w", encoding="utf8") as f:
            f.writelines(s + "\n" for _, s in sorted(rows))
        print(name, len(rows))


def crop(a):
    rng, seen, n = random.Random(1), {fold(s) for f in a.without for s in lines(f)}, 0
    with open(a.out, "w", encoding="utf8") as f:
        for s in lines(a.text):
            for clause in re.split(r'[,;:—–()«»"]+| - ', s):
                w = clause.strip(" .!?…").split()
                if len(w) > 11:
                    k = rng.randint(4, 11)
                    at = rng.randint(0, len(w) - k)
                    w = w[at:at + k]
                t = " ".join(w)
                if len(w) >= 3 and fold(t) and fold(t) not in seen:
                    seen.add(fold(t))
                    n += 1
                    f.write(t[0].upper() + t[1:] + rng.choice(["."] * 4 + ["?", "!", ""]) + "\n")
    print(n)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    do = ap.add_subparsers(dest="do", required=True)
    for name in ("split", "crop"):
        p = do.add_parser(name)
        p.add_argument("text")
        p.add_argument("out")
        p.add_argument("--not", dest="without", nargs="*", default=[])
    p = do.add_parser("train")
    p.add_argument("out")
    p.add_argument("--train", nargs="+", required=True)
    p.add_argument("--dev", nargs="+", required=True)
    p.add_argument("--agree", type=float, default=0.995)
    p.add_argument("--words", type=int, default=2**13)
    p.add_argument("--parts", type=int, default=2**11)
    p.add_argument("--forms", type=int, default=2**13)
    p.add_argument("--d", type=int, default=128)
    p.add_argument("--heads", type=int, default=4)
    p.add_argument("--layers", type=int, default=2)
    p.add_argument("--ff", type=int, default=384)
    p.add_argument("--epochs", type=int, default=7)
    p.add_argument("--batch", type=int, default=512)
    p.add_argument("--rate", type=float, default=3e-3)
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--threads", type=int, default=2)
    p.add_argument("--device", default="cpu")
    a = ap.parse_args()
    {"split": split, "crop": crop, "train": train}[a.do](a)


if __name__ == "__main__":
    main()
