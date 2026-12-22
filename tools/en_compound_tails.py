"""Second elements of English compounds and their reading inside a compound -> data/en_compound_tails.tsv

    python tools/en_compound_tails.py WORK/en_lex.tsv > data/en_compound_tails.tsv

WORK/en_lex.tsv is the lexicon list tools/build_data.py writes, with the rows of CMUdict (BSD) and tools/en_fix.tsv only: the
other word list, Moby, has the rare words that are no second elements (aback, adon, agate). For every way to cut a word of the list into
two words of the list (each 3+ letters) the reading after the first word's reading is counted per second word. A second word
is kept when it is a word of its own, its most frequent reading carries a secondary stress (a full word, not a suffix or a
name ending: -room, -stand, -keeper, not -berg), at least 2 words have it, and it covers at least half of the cuts.
"""
import collections, re, sys, unicodedata


def main(path):
    lex = {}
    for line in open(path, encoding="utf8"):
        w, *p = line.rstrip("\n").split("\t")
        if re.fullmatch("[a-z]+", w):
            lex[w] = p
    seen, cuts = collections.defaultdict(collections.Counter), collections.Counter()
    for w in sorted(lex):
        for i in range(3, len(w) - 2):
            a, b = w[:i], w[i:]
            if a not in lex or b not in lex:
                continue
            cuts[b] += 1
            heads = [h[:-1] + "ts" if h.endswith("ʦ") else h for h in lex[a]]
            for r in sorted({v[len(h):] for v in lex[w] for h in heads if "ˈ" in h and v.startswith(h)} - {""}):
                seen[b][r] += 1
    for b in sorted(seen):
        r, n = min(seen[b].items(), key=lambda x: (-x[1], x[0]))
        # sel-lout gives "lout" the reading of "out": the first sound has to be the word's own
        first = {re.sub("[ˈˌ]", "", p)[0].replace("ɐ", "ə") for p in lex[b]}
        if "ˌ" in r and n >= 2 and 2 * n >= cuts[b] and re.sub("[ˈˌ]", "", r)[0] in first:
            print(f"{b}\t{unicodedata.normalize('NFD', r)}")


if __name__ == "__main__":
    main(sys.argv[1])
