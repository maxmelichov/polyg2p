#!/usr/bin/env python3
"""Train the Amharic context model (src/am_context.rs): is ይሰጣል "he gives" or "it is given", is አለ "he said" or "there is"?

The two readings are spelled alike, but other forms of the same verbs are not: ሰጠ "gave" and ተሰጠ "was given", ብሏል "has said" and የለም "there is not".
Sentences with such a form get the ambiguous form in its place, and the label is the form that stood there. No reading was labelled by hand or by a
language model. Text: Amharic News Text classification dataset (Azime and Mohammed 2021, CC BY 4.0), train.csv.

usage: am_context.py train.csv OUT.bin [--words data/am_context.tsv] [--exam exam.json]   (needs scikit-learn)
OUT.bin: the bias as f32, the step as f32, then 65,536 weights i8 (little endian); a positive sum is the long reading (passive, "there is").
exam.json: [[word, sentence, offset], ...], sentences that are left out of the training data.
"""
import argparse, collections, csv, json, re, struct, zlib
csv.field_size_limit(10**9)
SIZE = 65536
VERBS = "ሰጠ ሰራ መራ ሰማ ጠራ ዘጋ ረዳ ገዛ ፈታ መታ ሸጠ ነዳ በላ".split()
SAY = {"የለም": ("አለ", 1), "ነበረ": ("አለ", 1), "ብሏል": ("አለ", 0), "ተናገረ": ("አለ", 0), "የሉም": ("አሉ", 1), "ብለዋል": ("አሉ", 0), "ተናገሩ": ("አሉ", 0),
       "ብላለች": ("አለች", 0), "የለችም": ("አለች", 1), "ያለምንም": ("ያለ", 0), "የሌለ": ("ያለ", 1), "የነበረ": ("ያለ", 1)}
SIGN = {"።": ".", ".": ".", "?": "?", "!": "!", "፣": ",", ",": ",", "፤": ","}
WORD = re.compile(r"[\u1200-\u135a]+")
FOLD = {}
for a, b in ("ሠሰ", "ጸፀ", "ዐአ", "ሐሀ", "ኀሀ", "ኸሀ"):
    for k in range(7):
        FOLD[ord(a) + k] = ord(b) + k
FOLD.update({ord(a): b for a, b in ("ኣአ", "ዓአ", "ሃሀ", "ሓሀ", "ኃሀ", "ኻሀ")})


def order(c, k):
    return chr((ord(c) & ~7) | k)


def forms(b):
    """past form -> (imperfective form, 0 active or 1 passive)"""
    x, y = b
    e = y == "ጠ"
    y5, ya, yu = order(y, 5), order(y, 3), order(y, 1)
    fin, yo = (y5, order(y, 0)) if e else (ya, ya)
    r = {}
    for cls, t in ((0, ""), (1, "ተ")):
        s = t + x
        r.update({s + y: ("ይ" + x + ya + "ል", cls), s + yu: ("ይ" + x + ya + "ሉ", cls), s + y5 + "ቷል": ("ይ" + x + ya + "ል", cls),
                  s + y5 + "ተዋል": ("ይ" + x + ya + "ሉ", cls), s + y5 + "ታለች": ("ት" + x + ya + "ለች", cls)})
        for p, q in (("የ", "የሚ"), ("እንደ", "እንደሚ"), ("ስለ", "ስለሚ"), ("በ", "በሚ"), ("ከ", "ከሚ"), ("ለ", "ለሚ")):
            r.update({p + s + y: (q + x + fin, cls), p + s + yu: (q + x + yu, cls), p + s + yo + "ው": (q + x + yo + "ው", cls),
                      p + s + ya + "ቸው": (q + x + ya + "ቸው", cls), p + s + yu + "ት": (q + x + yu + "ት", cls)})
        r.update({"አል" + s + y + "ም": ("አይ" + x + fin + "ም", cls), "አል" + s + yu + "ም": ("አይ" + x + yu + "ም", cls)})
    n = y if e else ya
    for a, z in (("ለመ", "ሊ"), ("መ", "እንዲ")):
        r[a + order(x, 5) + n + "ት"] = (z + x + fin, 0)
        r[a + x + n + "ት"] = (z + x + fin, 1)
    return r


CLEAR = {}
for v in VERBS:
    for k, f in forms(v).items():
        CLEAR[k] = None if CLEAR.get(k, f) != f else f
CLEAR = {k: f for k, f in CLEAR.items() if f} | SAY
AMBIGUOUS = collections.defaultdict(set)
for w, k in CLEAR.values():
    AMBIGUOUS[w].add(k)
AMBIGUOUS = {w for w, k in AMBIGUOUS.items() if len(k) == 2}
SAID = {w for w, _ in SAY.values()}


def other_verbs(counts):
    """past forms of verbs of three consonants -> 0 active, 1 passive (ከፈለ, ተከፈለ), for verbs whose two forms are both common: they teach the
    model what an object or a "by" phrase looks like, under the name `*`"""
    out = {}
    for w in counts:
        if len(w) != 3 or any(c not in ORDER or ORDER[c] != 0 for c in w) or w[0] in "ተአየበለከ":
            continue
        x, y, z = w
        y5, zu = order(y, 5), order(z, 1)
        tails = [x + y + z, x + y + zu, x + y5 + order(z, 5) + "ዋል", x + y5 + order(z, 6) + "ል", x + y5 + z + "ዋል", x + y5 + order(z, 3) + "ለች"]
        act, pas = sum(counts[s] for s in tails), sum(counts["ተ" + s] for s in tails)
        if min(act, pas) < 40 or not 0.15 < act / (act + pas) < 0.85:
            continue
        for p in ("", "የ", "እንደ", "ስለ", "በ", "ከ", "ለ"):
            for s in tails if not p else tails[:2] + [x + y + z + "ው", x + y + zu + "ት"]:
                out[p + s], out[p + "ተ" + s] = 0, 1
    return out


def features(words, i, end):
    """Of word i among the Ethiopic words of the sentence (homophone letters folded); end: the sign right after it. The same as `features` in src/am_context.rs."""
    w = words[i]
    if w == "*":
        y, v = "V", "*"
    elif w in SAID:
        y, v = "S", w
    else:
        y, v = "V", re.sub("^(የሚ|እንደሚ|ስለሚ|በሚ|ከሚ|ለሚ|እንዲ|ሊ|ይ|ት|አይ)", "", w)[:1]
    f = ["w=" + w, "v=" + v, "end=" + end + y, f"n={min(i, 8)}{y}"]
    for k in range(1, min(i, 8) + 1):
        x = words[i - k]
        a, b = min(k, 4), x[-1]
        f += [f"L{a}={x}{y}", f"L={x}|{v}", f"s{a}={b}{y}", f"t{a}={x[-2:]}{y}", f"p{a}={x[0]}{b}{y}", f"q{min(k, 3)}={x[:3]}|{v}"]
        if b == "ን":
            f.append(f"o{min(k, 6)}|{v}")
        if x[0] == "በ":
            f.append(f"b{min(k, 6)}|{v}")
    for k, x in enumerate(words[i + 1:i + 5], 1):
        f += [f"R{k}={x}{y}", f"R{k}={x}|{v}", f"S{k}={x[-1]}{y}", f"P{k}={x[:2]}{y}"]
    return f


def bucket(s):
    h = 0x811C9DC5
    for c in s.encode():
        h = (h ^ c) * 0x01000193 & 0xFFFFFFFF
    return (h ^ h >> 16) % SIZE


def pieces(path):
    seen = set()
    for r in csv.reader(open(path, encoding="utf8")):
        for t in r:
            if len(t) < 60:
                continue
            for s in re.split(r"(?<=[።?!])|\n", t.replace("፡፡", "።").replace("::", "።")):
                s = " ".join(s.split())
                if len(s) < 25 or s in seen:
                    continue
                seen.add(s)
                cur = []
                for x in s.split(" "):
                    if sum(map(len, cur)) + len(cur) + len(x) > 300:
                        yield " ".join(cur)
                        cur = []
                    cur.append(x)
                yield " ".join(cur)


def split(s):
    """(Ethiopic words folded, sign after each)"""
    ms = list(WORD.finditer(s))
    return [m.group().translate(FOLD) for m in ms], [SIGN.get(s[m.end():m.end() + 1], "") for m in ms], ms


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("text"); ap.add_argument("out"); ap.add_argument("--words"); ap.add_argument("--exam"); ap.add_argument("--c", type=float, default=0.3); ap.add_argument("--other", type=float, default=0.3, help="weight of the other verbs")
    a = ap.parse_args()
    import numpy as np
    from scipy.sparse import csr_matrix
    from sklearn.linear_model import LogisticRegression
    exam = json.load(open(a.exam, encoding="utf8")) if a.exam else []
    held = {" ".join(split(s)[0][:12]) for _, s, _ in exam}
    X, Y, W, T = [], [], [], []
    counts = collections.Counter(w for s in pieces(a.text) for w in split(s)[0])
    global ORDER
    ORDER = {chr(b + k): k for b in range(0x1200, 0x1358, 8) for k in range(7)}
    more = {w: k for w, k in other_verbs(counts).items() if w not in CLEAR and w not in AMBIGUOUS}
    print("other verbs:", len(more), "forms")
    for s in pieces(a.text):
        ws, end, _ = split(s)
        if " ".join(ws[:12]) in held:
            continue
        for i, w in enumerate(ws):
            if w in more:
                X.append(sorted({bucket(f) for f in features(ws[:i] + ["*"] + ws[i + 1:], i, end[i])})); Y.append(more[w]); W.append("*"); T.append(zlib.crc32(s.encode()) % 10 == 0)
        if any(w in AMBIGUOUS for w in ws):
            continue
        hits = [i for i, w in enumerate(ws) if w in CLEAR and CLEAR[w][0] in AMBIGUOUS]
        labels = [CLEAR[ws[i]][1] for i in hits]
        for i in hits:
            ws[i] = CLEAR[ws[i]][0]
        for i, k in zip(hits, labels):
            X.append(sorted({bucket(f) for f in features(ws, i, end[i])})); Y.append(k); W.append(ws[i]); T.append(zlib.crc32(s.encode()) % 10 == 0)
    def matrix(rows):
        ptr = np.cumsum([0] + [len(r) for r in rows]); ix = np.array([i for r in rows for i in r])
        return csr_matrix((np.ones(len(ix), np.float32), ix, ptr), shape=(len(rows), SIZE))
    Y, T, said = np.array(Y), np.array(T), np.array([w in SAID for w in W]); M = matrix(X)
    star = np.array([w == "*" for w in W]); weight = np.where(star, a.other, 1.0)
    m = LogisticRegression(C=a.c, max_iter=400).fit(M[~T], Y[~T], sample_weight=weight[~T])
    common = collections.defaultdict(collections.Counter)
    for w, y, t in zip(W, Y, T):
        if not t:
            common[w][y] += 1
    for name, sel in (("gives / is given", ~said & ~star), ("other verbs", star), ("said / there is", said)):
        te = T & sel; p = m.predict(M[te]); b = np.array([common[w].most_common(1)[0][0] if common[w] else 0 for w, x in zip(W, te) if x])
        print(f"{name}: {sel.sum()} sentences, held out {te.sum()}: right {(p == Y[te]).mean():.3f}, the commonest reading {(b == Y[te]).mean():.3f}")
    m = LogisticRegression(C=a.c, max_iter=400).fit(M, Y, sample_weight=weight)
    c = m.coef_[0]; step = np.abs(c).max() / 127; q = np.round(c / step).astype(np.int8)
    open(a.out, "wb").write(struct.pack("<ff", m.intercept_[0], step) + q.tobytes())
    print("weights", int((q != 0).sum()), "of", SIZE)
    if a.words:
        open(a.words, "w", encoding="utf8").write("# Amharic words with two readings that the context decides; built by tools/am_context.py\n" + "\n".join(sorted(AMBIGUOUS)) + "\n")
    if exam:
        with open(a.exam + ".pred", "w") as f:
            for w, s, o in exam:
                ws, end, ms = split(s); i = next(k for k, x in enumerate(ms) if x.start() == o)
                z = m.intercept_[0] + sum(float(q[j]) * step for j in {bucket(x) for x in features(ws, i, end[i])})
                print(w, int(z > 0), round(float(z), 3), sep="\t", file=f)


if __name__ == "__main__":
    main()
