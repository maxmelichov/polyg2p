"""Ukrainian stress statistics from Wiktionary with limits. NOT what ships yet: data/uk_stem.tsv and data/uk_suffix.tsv are those of version 0.3.0
(tools/uk_stress.py), which hold whole words as keys. They are to be replaced by these once other data covers the loss: by themselves, with
Hrinchenko's dictionary read first, they made three times as many words in everyday sentences wrong as right (docs/results/uk.md).

    python tools/uk_kaikki.py kaikki.org-dictionary-Ukrainian.jsonl kaikki_lex.tsv > /dev/null
    python tools/uk_stress_limited.py --kaikki kaikki_lex.tsv --hrinchenko all.tsv --out DIR

Wiktionary is share-alike, so the two files are counts and must not become a word list: LIMITS. Starts have at most 8 letters, endings at most 9; no
key is a whole word of the source; at least three dictionary entries stand behind a key, all forms of one entry counted once; no more rows than
version 0.3.0 had. The files are checked at the end.
"""
import argparse
import collections
import os
import re
import sys

from wordfreq import zipf_frequency

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from test_words import uncounted  # noqa: E402
from uk_stress import VL, vowel_letters  # noqa: E402

# file: longest key, most rows; entries behind a key
LIMITS = {"uk_stem.tsv": (8, 26383), "uk_suffix.tsv": (9, 14311)}
ENTRIES = 3
# weight of words (see `weight`) that a key must set right beyond those it spoils
GAIN = 3


def over_limits(folder, words):
    """what in the two files of `folder` is beyond LIMITS; words: every word of the source"""
    bad = []
    for name, (longest, most) in LIMITS.items():
        rows = [l.rstrip("\n").split("\t") for l in open(os.path.join(folder, name), encoding="utf8")]
        if len(rows) > most:
            bad.append(f"{name}: {len(rows)} rows, {most} allowed")
        bad += [f"{name}: {k} has {len(k)} letters" for k, *_ in rows if len(k) > longest]
        bad += [f"{name}: {k} is a word of the source" for k, *_ in rows if k in words]
        bad += [f"{name}: {k} rests on {n} entries" for k, _, n, *_ in rows if int(n) < ENTRIES]
    return bad


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=".")
    ap.add_argument("--kaikki", required=True, help="kaikki_lex.tsv from tools/uk_kaikki.py, with kaikki_lex_words.txt beside it")
    ap.add_argument("--hrinchenko", default=None, help="all forms of his dictionary (tools/uk_hrinchenko.py build): read before the "
                    "counts, so these words count a fifth here; his stress is not looked at")
    a = ap.parse_args()
    lex, entries = {}, {}
    for line in open(a.kaikki, encoding="utf8"):
        w, v, of = line.rstrip("\n").split("\t")
        if re.fullmatch(r"[а-яіїєґ']+", w):
            lex[w] = sorted({int(x) for x in v.split(",")})
            entries[w] = set(of.split("|"))
    words = {l.rstrip("\n") for l in open(a.kaikki.rsplit(".", 1)[0] + "_words.txt", encoding="utf8")}
    # a frequent word counts for more: 1 for a rare one, 2 at three in a million, 30 at a hundred in a million
    weight = lambda w: 1 + 10 ** max(zipf_frequency(w, "uk") - 2.5, 0)
    # a word with two readings (наро́ду, на́роду) shares its weight among them: left out, it would leave its ending to rare words (за́роду)
    train = {w: st for w, st in lex.items() if len(vowel_letters(w)) >= 2 and not uncounted(w)}
    (longest_start, most_starts), (longest_end, most_ends) = LIMITS["uk_stem.tsv"], LIMITS["uk_suffix.tsv"]
    printed = set()
    if a.hrinchenko:
        from uk_hrinchenko import MODERN

        printed = {w for w in (l.split("\t")[0] for l in open(a.hrinchenko, encoding="utf8")) if not MODERN.match(w) and not uncounted(w)}
    data = [(w, sts, weight(w) / len(sts) * (0.2 if w in printed else 1), len(vowel_letters(w))) for w, sts in sorted(train.items())]
    says = {}  # what the rows so far say of a word
    default = lambda w: int(w[-1] in VL)  # the last vowel before a consonant, else the last but one

    def grow(lengths, key, turn, most):
        """key -> (stress, entries, purity). Short keys first; a longer one is kept when it sets right words of more weight than it spoils, by GAIN"""
        kept, gain = {}, {}
        for k in lengths:
            of = collections.defaultdict(list)
            for x in data:
                if len(x[0]) > k:
                    of[key(x[0], k)].append(x)
            for s, xs in of.items():
                n = len(set().union(*(entries.get(x[0], {x[0]}) for x in xs)))
                if s in words or n < ENTRIES:
                    continue
                cnt = collections.Counter()
                for _, sts, q, nv in xs:
                    for st in sts:
                        cnt[turn(st, nv)] += q
                best, c = cnt.most_common(1)[0]
                more = c - sum(q for w, sts, q, _ in xs if says.get(w, default(w)) in sts)
                if more >= GAIN:
                    kept[s], gain[s] = (best, n, c / sum(cnt.values())), more
                    for w, _, _, nv in xs:
                        if 0 <= turn(best, nv) < nv:
                            says[w] = turn(best, nv)
        for s in sorted(kept, key=lambda s: (gain[s], s))[: max(len(kept) - most, 0)]:
            del kept[s]
        return kept

    table = grow(range(1, longest_end + 1), lambda w, k: w[-k:], lambda st, nv: st, most_ends)
    stem = grow(range(4, longest_start + 1), lambda w, k: w[:k], lambda st, nv: nv - 1 - st, most_starts)
    with open(os.path.join(a.out, "uk_suffix.tsv"), "w", encoding="utf8") as f:
        for suf, (st, tot, pur) in sorted(table.items()):
            f.write(f"{suf}\t{st}\t{tot}\t{pur:.2f}\n")
    with open(os.path.join(a.out, "uk_stem.tsv"), "w", encoding="utf8") as f:
        for pre, (st, tot, _) in sorted(stem.items()):
            f.write(f"{pre}\t{st}\t{tot}\n")
    beyond = over_limits(a.out, words)
    if beyond:
        sys.exit("\n".join(beyond[:20]))
    print(len(stem), "starts,", len(table), "endings", file=sys.stderr)


if __name__ == "__main__":
    main()
