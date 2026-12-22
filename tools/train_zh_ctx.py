#!/usr/bin/env python3
"""Context weights for one-character Mandarin words with several readings (为, 地, 得, 长, ...): section [ctx] of zh.lex.

    uv run tools/train_zh_ctx.py OUT.tsv LABELS.tsv:SEGMENTED.txt ...

LABELS: `sentence<TAB>characters<TAB>pinyin`: AISHELL-3 training transcripts (Apache-2.0, surface tones) and the
human-reviewed pinyin of Tatoeba (CC BY 2.0 FR), only the dev parts of our hash splits (docs/results/zh.md).
SEGMENTED: the output of `g2p zh-segment` for the same sentences.
One multinomial logistic regression per character with an L1 penalty; the features are the neighbouring words and
characters (see `context()` in src/zh.rs, which must build the same strings):
    p<word before>  n<word after>  P<last character before>  N<first character after>  Q<two before>  M<two after>
    B<word before>|<word after>  R<each of the third to twelfth characters after>  Z<last character of the clause>
(`^` = clause edge)
"""
import argparse
import collections
import re

import numpy as np
from sklearn.feature_extraction import DictVectorizer
from sklearn.linear_model import LogisticRegression

# The characters whose context reading beat the dictionary one on the development sets.
CHARS = {
    "为": ("wei2", "wei4"), "得": ("de2", "de5", "dei3"), "地": ("de5", "di4"), "长": ("chang2", "zhang3"), "了": ("le5", "liao3"),
    "着": ("zhao2", "zhe5"), "薄": ("bao2", "bo2"), "只": ("zhi1", "zhi3"), "还": ("hai2", "huan2"), "中": ("zhong1", "zhong4"),
    "倒": ("dao3", "dao4"), "待": ("dai1", "dai4"), "供": ("gong1", "gong4"),
}
HAN = re.compile(r"[㐀-鿿豈-﫿\U00020000-\U0003ffff〇]")


def clauses(line):
    """[(word, readings)] per clause of a `a b / c` line whose words are given as 字字=a b."""
    out, cur = [], []
    for it in line.split(" / "):
        w, _, r = it.partition("=")
        if r and HAN.match(w[0]):
            cur.append((w, r.split(" ")))
        elif len(it) == 1 and it in ".,!?:;":
            out.append(cur)
            cur = []
        else:
            cur.append(("A", []))
    return out + [cur]


def context(ws, i):
    p, n = (ws[i - 1][0] if i else "^"), (ws[i + 1][0] if i + 1 < len(ws) else "^")
    left, right = "".join(w for w, _ in ws[:i])[-2:], "".join(w for w, _ in ws[i + 1:])[:2]
    rest = "".join(w for w, _ in ws[i + 1:])
    return ["p" + p, "n" + n, "P" + (left[-1:] or "^"), "N" + (right[:1] or "^"), "Q" + (left or "^"), "M" + (right or "^"), f"B{p}|{n}"] + sorted({"R" + c for c in rest[2:12]}) + ["Z" + (rest[-1:] or "^")]


def tokens(labels, seg):
    """(char, default reading, features, gold reading) of every one-character word."""
    for l, s in zip(open(labels, encoding="utf8"), open(seg, encoding="utf8")):
        _, h, g = l.rstrip("\n").split("\t")
        h, g = h.split(" "), g.split(" ")
        if any(len(x) != 1 for x in h):
            continue
        k = 0
        rows = []
        for ws in clauses(s.rstrip("\n")):
            for i, (w, r) in enumerate(ws):
                if len(r) == 1 and k < len(g):
                    # undo the third-tone sandhi of the label
                    y = g[k]
                    if y[-1] == "2" and k + 1 < len(g) and g[k + 1][-1] in "23" and r[0] == y[:-1] + "3":
                        y = r[0]
                    rows.append((w, r[0], context(ws, i), y))
                k += len(r)
        if k == len(g):
            yield from rows


def fit(rows, C=1.5):
    """{reading: {feature: weight}} plus the bias under the feature ''."""
    v = DictVectorizer()
    X = v.fit_transform([dict.fromkeys(f, 1.0) for f, _ in rows]).tocsr()
    X.indices, X.indptr = X.indices.astype(np.int32), X.indptr.astype(np.int32)
    names, y = v.get_feature_names_out(), np.array([y for _, y in rows])
    out = {}
    for c in sorted(set(y)):  # one against the rest
        m = LogisticRegression(C=C, l1_ratio=1.0, solver="liblinear", random_state=0).fit(X, y == c)
        w = m.coef_[0]
        out[c] = {"": round(float(m.intercept_[0]), 1), **{names[j]: round(float(w[j]), 1) for j in np.nonzero(np.abs(w) >= 0.15)[0]}}
    return out


def predict(model, f):
    return max(model, key=lambda c: sum(model[c].get(x, 0.0) for x in [""] + f))


def main():
    a = argparse.ArgumentParser()
    a.add_argument("out")
    a.add_argument("data", nargs="+")
    o = a.parse_args()
    data = collections.defaultdict(list)
    for d in o.data:
        for c, _, f, y in tokens(*d.split(":")):
            data[c].append((f, y))
    with open(o.out, "w", encoding="utf8") as w:
        w.write("# context weights of tools/train_zh_ctx.py; trained on AISHELL-3 (Apache-2.0) and Tatoeba (CC BY 2.0 FR) transcripts\n")
        for c, readings in CHARS.items():
            for y, fs in fit([(f, y) for f, y in data[c] if y in readings]).items():
                w.write(f"{c}\t{y}\t" + " ".join(f"{k}={round(x * 10)}" for k, x in fs.items()) + "\n")


if __name__ == "__main__":
    main()
