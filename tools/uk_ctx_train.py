"""Linear context model that picks one of the stresses uk_accents.lex allows for a form (src/uk.rs). NOT SHIPPED: put the
output beside uk_accents.lex in your data directory as uk_ctx.bin (see tools/uk_build_lex.py for the licence question).

usage: uk_ctx_train.py uk.tsv rows.jsonl out.bin [--epochs 6] [--bits 16]

uk.tsv: tools/uk_build_lex.py; rows.jsonl: tools/uk_ctx_rows.py (its `hm` words are the training items, the first 4000 rows are
held out). A reading is described by its grammar codes (`g` genitive singular, `N` nominative plural, `x` verb ...), a context by
the neighbouring words and their endings; the score of a reading is the sum of the hashed weights of all pairs, plus a weight for
the form itself. File: bits, scale (f32), 2^bits i8 weights.
"""
import argparse, json, math, random, re, struct


def fnv(s):
    h = 0x811C9DC5
    for b in s.encode():
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return h ^ (h >> 15)


def context(words, i):
    """words: tokens of the sentence (lower case, punctuation as its own token)"""
    at = lambda k: words[k] if 0 <= k < len(words) else "#"
    p1, p2, n1, n2 = at(i - 1), at(i - 2), at(i + 1), at(i + 2)
    f = ["", "p=" + p1, "q=" + p2, "n=" + n1, "m=" + n2]
    for t, w in (("p", p1), ("q", p2), ("n", n1), ("m", n2)):
        f += [t + "2" + w[-2:], t + "3" + w[-3:]]
    f.append("pn" + p1[-2:] + "|" + n1[-2:])
    f.append("pq" + p1[-2:] + "|" + p2)
    return f


def feats(word, ctx, st, codes, mask):
    f = [fnv(f"{word}|{st}") & mask, fnv(f"{word[-3:]}|{st}|{codes}") & mask]
    for c in ctx:
        f.append(fnv(f"{c}|{codes}") & mask)
        f += [fnv(f"{c}|{x}") & mask for x in codes if len(codes) > 1]
    return f


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("tsv"); ap.add_argument("rows"); ap.add_argument("out")
    ap.add_argument("--epochs", type=int, default=6); ap.add_argument("--bits", type=int, default=16)
    ap.add_argument("--l2", type=float, default=2e-6); ap.add_argument("--lr", type=float, default=0.15)
    a = ap.parse_args()
    amb = {}
    for l in open(a.tsv, encoding="utf8"):
        f = l.rstrip("\n").split("\t")
        if len(f) > 2:
            amb[f[0]] = [(int(x.split(":")[0]), x.split(":")[1]) for x in f[2:]]
    mask = (1 << a.bits) - 1
    items, held = [], []
    V = "аеєиіїоуюя"
    for n, l in enumerate(open(a.rows, encoding="utf8")):
        r = json.loads(l)
        if not r["hm"]:
            continue
        toks = [(m.start(), m.group()) for m in re.finditer(r"[а-щьюяґєії']+|[^\sа-щьюяґєії']", r["t"])]
        words = [w for _, w in toks]
        where = {p: i for i, (p, _) in enumerate(toks)}
        for start, ln, _, chosen in r["hm"]:
            i = where.get(start)
            if i is None or words[i] not in amb:
                continue
            w = words[i]
            st = sum(c in V for c in w[chosen + 1 :])
            opts = amb[w]
            y = [k for k, (s, _) in enumerate(opts) if s == st]
            # readings with the same grammar are free variants: context says nothing about them
            if not y or len({c for _, c in opts}) < 2:
                continue
            ctx = context(words, i)
            (held if n < 4000 else items).append((w, [feats(w, ctx, s, c, mask) for s, c in opts], y[0]))
    print(len(items), "training items,", len(held), "held out", flush=True)
    W = [0.0] * (mask + 1)
    G = [1e-6] * (mask + 1)

    def acc(d):
        return sum(max(range(len(o)), key=lambda k: sum(W[j] for j in o[k])) == y for _, o, y in d) / max(1, len(d))

    cnt = {}
    for w, _, _ in items:
        cnt[w] = cnt.get(w, 0) + 1
    random.seed(0)
    for ep in range(a.epochs):
        random.shuffle(items)
        for w, o, y in items:
            s = [sum(W[j] for j in f) for f in o]
            m = max(s)
            e = [math.exp(x - m) for x in s]
            z = sum(e)
            wt = 1 / math.sqrt(1 + cnt[w] / 50)  # a frequent form does not drown the rest
            for k, f in enumerate(o):
                g = (e[k] / z - (k == y)) * wt
                if abs(g) < 1e-3:
                    continue
                for j in f:
                    gj = g + a.l2 * W[j]
                    G[j] += gj * gj
                    W[j] -= a.lr * gj / math.sqrt(G[j])
        print("epoch", ep + 1, "train", round(acc(items[:20000]), 4), "held out", round(acc(held), 4), flush=True)
    scale = max(abs(x) for x in W) / 127
    q = [max(-127, min(127, round(x / scale))) for x in W]
    with open(a.out, "wb") as f:
        f.write(struct.pack("<If", a.bits, scale) + struct.pack(f"<{len(q)}b", *q))
    print("bytes", 8 + len(q), "nonzero", sum(1 for x in q if x))


if __name__ == "__main__":
    main()
