# /// script
# requires-python = ">=3.10"
# dependencies = ["pyarrow"]
# ///
r"""Training data of the Lithuanian stress tagger and its exception list, from two CC BY 4.0 sources (see NOTICE).

usage: lt_stress_data.py LEXICON.tsv CORPUS.parquet OUTDIR

  LEXICON  g2p-lt-lexicon.tsv, `word <TAB> phones`: the stressed vowel (or the sonorant of a mixed diphthong) is an
           upper-case phone, a long one has two letters (`aA`), a short stressed one a single letter (`A`)
  CORPUS   lt-stressed-corpus, column `stressed_text_unicode`: grave = stressed short, acute / tilde = stressed long

Writes `{train,dev,test}.tsv` for `train_stress.py` and `codes_{train,dev,test}.tsv` for `src/bin/lt_stress.rs`; a word
is test / dev by sha256(word) % 20 (0-1 / 2). The corpus is read for its dev sentences only (sha256(sent_id) % 5 != 0).
Then:

  train_stress.py OUTDIR/train.tsv data/lt-stress.g2p --dev OUTDIR/dev.tsv --epochs 20
  cargo run --release --bin lt_stress -- OUTDIR/codes_train.tsv > exceptions.tsv   # and dev, test; join the three
  cargo run --release --bin build_lex -- exceptions.tsv data/lt-stress.lex

The list also holds the readings of frequent words (`frequent.txt`: three times or more in those sentences), so that the
tagger is not asked for them. Every reading stays the one of the machine that makes the list. `lt_stress` must be built with
the list of the exceptions alone, from the step before; it leaves out words that are already listed:

  (cut -f1 exceptions.tsv; cat OUTDIR/frequent.txt) | sort -u > words.txt
  cargo run --release --bin lt_stress -- words.txt > full.tsv
  awk -F'\t' '!seen[$1]++' full.tsv exceptions.tsv > list.tsv
  cargo run --release --bin build_lex -- list.tsv data/lt-stress.lex
"""
import collections
import hashlib
import re
import sys
import unicodedata

import pyarrow.parquet as pq

V = set("aąeęėiįyouųū")
DIPH = {"ai", "au", "ei", "eu", "ui", "ie", "uo"}
PH = {p for v in ("a", "e", "i", "u", "o") for p in (v, v * 2, v.upper(), v.upper() + v, v + v.upper())}
PH |= {"ea", "Ea", "eA", "ie", "Ie", "iE", "uo", "Uo", "uO"}
SON = {"R", "L", "M", "N", "J", "W"}


def bucket(x, n):
    return int(hashlib.sha256(x.encode()).hexdigest(), 16) % n


def nuclei(w):
    """Start and end of every syllable nucleus, as `src/lt.rs`; a mixed diphthong (al, an ...) keeps its sonorant."""
    r, i = [], 0
    while i < len(w):
        soft = w[i] == "i" and i > 0 and w[i - 1] not in V and w[i + 1 : i + 2] in set("aouąųū")
        if w[i] in V and not soft:
            e = i + 2 if w[i : i + 2] in DIPH else i + 1
            if e == i + 1 and w[i] in "aeiu" and w[e : e + 1] in ("l", "m", "n", "r") and (e + 1 >= len(w) or w[e + 1] not in V):
                r.append((i, e + 1))
            else:
                r.append((i, e))
            i = e
        else:
            i += 1
    return r


def lexicon(path):
    """word -> (stressed nucleus or None, long, short-o flags)"""
    out = {}
    for line in open(path, encoding="utf8"):
        w, p = line.rstrip("\n").split("\t")
        if w == "word" or not re.fullmatch("[a-ząčęėįšųūž]+", w):
            continue
        n, v, st = nuclei(w), [], []
        for x in (x.replace("'", "") for x in p.split()):
            if x in PH:
                v.append(x)
                if x != x.lower():
                    st.append(len(v) - 1)
            elif x in SON and x != "N" and (not st or st[-1] != len(v) - 1):
                st.append(len(v) - 1)
        if len(v) != len(n) or len(st) > 1:
            continue
        o = "".join("s" if v[i] in ("o", "O") else "l" for i, (a, _) in enumerate(n) if w[a] == "o")
        out[w] = (st[0], len(v[st[0]]) == 2 and v[st[0]].lower() not in ("ie", "uo"), o) if st else (None, False, o)
    return out


def corpus(path):
    c = collections.defaultdict(collections.Counter)
    for b in pq.ParquetFile(path).iter_batches(2000, columns=["sent_id", "stressed_text_unicode"]):
        for r in b.to_pylist():
            if bucket(r["sent_id"], 5) == 0:
                continue
            text = unicodedata.normalize("NFD", r["stressed_text_unicode"])
            for m in re.finditer(r"[^\W\d_]+(?:[̀-ͯ]+[^\W\d_]*)*", text):
                plain, marks = "", []
                for ch in m.group(0).lower():
                    if ch in "̀́̃":
                        marks.append((len(unicodedata.normalize("NFC", plain)) - 1, ch != "̀"))
                    else:
                        plain += ch
                w = unicodedata.normalize("NFC", plain)
                if len(marks) == 1 and w.isalpha():
                    k = [i for i, (a, e) in enumerate(nuclei(w)) if a <= marks[0][0] < e]
                    if k:
                        c[w][k[0], marks[0][1]] += 1
    return c


def main():
    lex, corp, out = lexicon(sys.argv[1]), corpus(sys.argv[2]), sys.argv[3]
    words = {w: v for w, v in lex.items() if v[0] is not None}
    for w, c in corp.items():
        (k, lng), n = c.most_common(1)[0]
        if w not in words or n > 1:
            words[w] = (k, lng, lex.get(w, (0, 0, None))[2])
    with open(f"{out}/frequent.txt", "w", encoding="utf8") as g:
        g.writelines(f"{w}\n" for w, c in sorted(corp.items()) if sum(c.values()) >= 3)
    f = {(p, s): open(f"{out}/{p}{s}.tsv", "w", encoding="utf8") for p in ("", "codes_") for s in ("train", "dev", "test")}
    for w, (k, lng, o) in sorted(words.items()):
        n = nuclei(w)
        if not 2 <= len(n) or len(w) > 32 or k > 9:
            continue
        b = bucket(w, 20)
        s = "test" if b < 2 else "dev" if b == 2 else "train"
        flags = ",".join(f"{a}:{int(x == 's')}" for a, x in zip([a for a, _ in n if w[a] == "o"], o or ""))
        f["", s].write(f"{w}\t{','.join(str(a) for a, _ in n)}\t{k}\t{int(not lng)}\t{flags}\n")
        f["codes_", s].write(f"{w}\t{k}{'l' if lng else 's'}{o or ''}\n")


if __name__ == "__main__":
    main()
