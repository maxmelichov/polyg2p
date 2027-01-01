"""Derive Ukrainian stress data from Wiktionary (WikiPron ukr_cyrl_narrow, CC BY-SA).

WikiPron strips stress marks, but the narrow transcription reduces unstressed
vowels (а→ɐ, е/и→e, у→ʊ), so the stressed vowel is recoverable for most words:
it is the unique full vowel among a ɛ ɪ u, or, when there is none, the unique
о/і (which do not reduce).

Stress index = number of orthographic vowel letters AFTER the stressed one
(0 = final, 1 = penult, ...).

Outputs (in the current directory unless --out is given):
  uk_lex.tsv      word <TAB> stress_from_end[,alt...]      (CC BY-SA, data pack only)
  uk_suffix.tsv   ending <TAB> stress_from_end <TAB> words <TAB> purity   (aggregate; purity weighted by word frequency)
  uk_stem.tsv     word start <TAB> stress_from_start <TAB> count            (aggregate;
                  only starts whose words all stress the same syllable)

Lookup order in uk.rs: built-in table, lexicon, longest word start in uk_stem.tsv,
longest ending in uk_suffix.tsv, penult.

Test words (tools/test_words.py) are in uk_lex.tsv but not in the two statistics.

With --eval WORDS, holds the listed words out of the suffix statistics and reports
how well the ending rule predicts their stress (what rules-only mode will do).
"""
import os
SRC = os.environ.get("POLYG2P_SRC", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "sources"))
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
import argparse, collections, re, sys, unicodedata

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from test_words import is_test
from wordfreq import zipf_frequency

VL = "аеєиіїоуюя"
FULL = {"a": "а", "ɛ": "е", "ɪ": "и", "u": "у"}  # stressed-only vowel qualities
NUCLEI = set("aɐɛeɪiɔoʊu")


def vowel_letters(w):
    return [i for i, ch in enumerate(w) if ch in VL]


def nuclei(p):
    """IPA nuclei of a narrow transcription (skipping non-syllabic i̯ u̯)."""
    if "ä" in p or "ɯ" in p or "̣" in p:
        return None  # too narrow: skip the entry
    out = []
    chars = list(p)
    for k, ch in enumerate(chars):
        if ch in NUCLEI:
            nxt = chars[k + 1] if k + 1 < len(chars) else ""
            if nxt == "̯":  # non-syllabic
                continue
            out.append(ch)
    return out


def stress_of(w, p):
    """Set of possible stress indices (from the end) for one word/pronunciation."""
    vl = vowel_letters(w)
    nuc = nuclei(p)
    if nuc is None or len(nuc) != len(vl):
        return None
    nv = len(vl)
    if nv == 1:
        return {0}
    full = [k for k, n in enumerate(nuc) if n in FULL]
    if len(full) == 1:
        return {nv - 1 - full[0]}
    if len(full) > 1:
        return None
    amb = [k for k, n in enumerate(nuc) if n in "ɔi"]
    if len(amb) == 1:
        return {nv - 1 - amb[0]}
    return None


def load(path):
    rows = collections.defaultdict(list)
    for line in open(path, encoding="utf8"):
        w, p = line.rstrip("\n").split("\t")
        w = unicodedata.normalize("NFC", w).lower().replace("’", "'")
        if not re.fullmatch(r"[а-яіїєґ']+", w):
            continue
        rows[w].append(unicodedata.normalize("NFC", p.replace(" ", "")))
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=".")
    ap.add_argument("--eval", default=None, help="file of words to hold out and score")
    ap.add_argument("--min", type=int, default=2)
    ap.add_argument("--purity", type=float, default=0.6)
    ap.add_argument("--maxlen", type=int, default=12, help="longest ending and longest word start (uk.rs looks for 12)")
    ap.add_argument("--kaikki", default=None, help="kaikki_lex.tsv from tools/uk_kaikki.py: derive the statistics from "
                    "Wiktionary's accented paradigms (every inflected form) instead of WikiPron")
    ap.add_argument("--hrinchenko", default=None, help="all forms of Hrinchenko's dictionary (tools/uk_hrinchenko.py build): counted too, "
                    "for the words that the other source lacks")
    ap.add_argument("--stem-min", type=int, default=2)
    ap.add_argument("--stem-purity", type=float, default=1.0)
    a = ap.parse_args()
    rows = {} if a.kaikki else load(os.path.join(SRC, "ukr_cyrl_narrow.tsv"))
    lex = {}
    if a.kaikki:
        for line in open(a.kaikki, encoding="utf8"):
            w, v = line.rstrip("\n").split("\t")[:2]
            if re.fullmatch(r"[а-яіїєґ']+", w):
                lex[w] = sorted({int(x) for x in v.split(",")})
    for w, ps in rows.items():
        votes = set()
        for p in ps:
            s = stress_of(w, p)
            if s:
                votes |= s
        if votes:
            lex[w] = sorted(votes)
    with open(os.path.join(a.out, "uk_lex.tsv"), "w", encoding="utf8") as f:
        for w, st in sorted(lex.items()):
            f.write(f"{w}\t{','.join(map(str, st))}\n")
    if a.hrinchenko:  # after uk_lex.tsv is written: these words go into the statistics only
        for line in open(a.hrinchenko, encoding="utf8"):
            w, v = line.split("\t")[:2]
            if w not in lex and re.fullmatch(r"[а-яіїєґ']+", w):
                lex[w] = [int(v)]
    # a frequent word counts for more: 1 for a rare one, 2 at three in a million, 30 at a hundred in a million
    weight = lambda w: 1 + 10 ** max(zipf_frequency(w, "uk") - 2.5, 0)
    known = {w: st[0] for w, st in lex.items() if len(st) == 1 and len(vowel_letters(w)) >= 2}
    # a word with two readings (наро́ду, на́роду) shares its weight among them: left out, it would leave its ending to rare words (за́роду)
    counted = {w: st for w, st in lex.items() if len(vowel_letters(w)) >= 2}
    print("words", len(rows) or len(lex), "with stress", len(lex), "unambiguous polysyllables", len(known), file=sys.stderr)
    held = set()
    if a.eval:
        held = {l.strip() for l in open(a.eval, encoding="utf8")}
    train = {w: sts for w, sts in counted.items() if w not in held and not is_test(w)}
    stats, size = collections.defaultdict(collections.Counter), collections.Counter()
    for w, sts in train.items():
        for k in range(1, a.maxlen + 1):
            if len(w) > k:
                for st in sts:
                    stats[w[-k:]][st] += weight(w) / len(sts)
                size[w[-k:]] += 1
    table = {}
    for suf, cnt in stats.items():
        st, c = cnt.most_common(1)[0]
        if size[suf] >= a.min and c / sum(cnt.values()) >= a.purity:
            table[suf] = (st, size[suf], c / sum(cnt.values()))
    # longest-match lookup: an ending that predicts the same as its longest
    # shorter suffix in the table adds nothing
    kept = {}
    for suf in sorted(table, key=len):
        st = table[suf][0]
        shorter = next((kept[suf[k:]][0] for k in range(1, len(suf)) if suf[k:] in kept), None)
        if shorter != st:
            kept[suf] = table[suf]
    with open(os.path.join(a.out, "uk_suffix.tsv"), "w", encoding="utf8") as f:
        for suf, (st, tot, pur) in sorted(kept.items()):
            f.write(f"{suf}\t{st}\t{tot}\t{pur:.2f}\n")
    table = {s: v[0] for s, v in kept.items()}
    # word starts with a fixed stressed syllable counted from the start (stem stress)
    sstats = collections.defaultdict(collections.Counter)
    starts = collections.Counter()
    for w, sts in train.items():
        nv = len(vowel_letters(w))
        for k in range(4, a.maxlen + 1):
            if len(w) > k:
                starts[w[:k]] += 1
                for st in sts:
                    sstats[w[:k]][nv - 1 - st] += 1 / len(sts)
    stem = {}
    for pre, cnt in sstats.items():
        st, c = cnt.most_common(1)[0]
        tot = starts[pre]
        if tot >= a.stem_min and c / tot >= a.stem_purity:
            stem[pre] = (st, tot)
    skept = {}
    for pre in sorted(stem, key=len):
        shorter = next((skept[pre[:k]][0] for k in range(len(pre) - 1, 0, -1) if pre[:k] in skept), None)
        if shorter != stem[pre][0]:
            skept[pre] = stem[pre]
    with open(os.path.join(a.out, "uk_stem.tsv"), "w", encoding="utf8") as f:
        for pre, (st, tot) in sorted(skept.items()):
            f.write(f"{pre}\t{st}\t{tot}\n")
    stem = {s: v[0] for s, v in skept.items()}
    dist = collections.Counter(known.values())
    print("stress distribution", sorted(dist.items()), file=sys.stderr)
    if a.eval:
        ok = tot = 0
        default = collections.Counter()
        for w in held:
            if w not in known:
                continue
            tot += 1
            st = None
            nv = len(vowel_letters(w))
            for k in range(min(a.maxlen, len(w) - 1), 3, -1):
                if w[:k] in stem and stem[w[:k]] < nv:
                    st = nv - 1 - stem[w[:k]]
                    break
            if st is None:
                for k in range(a.maxlen, 0, -1):
                    if len(w) > k and w[-k:] in table:
                        st = table[w[-k:]]
                        break
            if st is None or st >= nv:
                default[known[w]] += 1
                st = 1 if nv >= 2 else 0
            ok += st == known[w]
        print(f"held-out stress accuracy {ok}/{tot} = {ok/max(tot,1):.1%}; no-rule words by true stress {sorted(default.items())}", file=sys.stderr)


if __name__ == "__main__":
    main()
