"""Gold for a second script: the transcriptions of the main spelling, given to the word in the other script.

usage: uv run tools/pairs_gold.py PAIRS.tsv OUT.tsv GOLD.tsv ...
PAIRS holds `word in the second script TAB word in the main script` (Wiktionary's "Cyrillic spelling of ...", or words converted by the
published letter table); GOLD are WikiPron lists of the main script. Evaluation only, the lists stay outside the repository.
"""
import collections
import sys
import unicodedata


def rows(f):
    for line in open(f, encoding="utf8"):
        c = unicodedata.normalize("NFC", line.rstrip("\n")).split("\t")
        if len(c) > 1 and c[0] and " " not in c[0]:
            yield c


def main():
    pairs, out, *gold = sys.argv[1:]
    ipa = collections.defaultdict(dict)
    for f in gold:
        for c in rows(f):
            ipa[c[0]][c[1]] = 1
    done = {(c[0], p): 1 for c in rows(pairs) for p in ipa.get(c[1], ())}
    with open(out, "w", encoding="utf8") as h:
        h.writelines(f"{w}\t{p}\n" for w, p in done)
    print(out, len({w for w, _ in done}), "words")


if __name__ == "__main__":
    main()
