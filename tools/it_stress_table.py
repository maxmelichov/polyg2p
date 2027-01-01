"""data/it_suffix.tsv: the stress of Italian words by their ending (2 to 9 letters), as vowel letters after the stressed one.

usage: it_stress_table.py PETROCCHI_DIR [OUT]      (it_lex.tsv of tools/it_stress.py in the current directory)

Counted: the words of Petrocchi's dictionary (tools/it_petrocchi.py) and, where that lacks the word, WikiPron's. WikiPron writes no
stress, but an open e or o shows it (it_lex.tsv); its other words count in the total only. An ending with two words or more of Petrocchi is
listed when three quarters of all known words agree; one without them when at least four words have it and 30 % of them show the stress.
Endings that say the same as a shorter one are left out, and so are words that end in a consonant (names and foreign words) and, unless
tools/count_tables.py counts the table that ships, test words.
"""
import collections, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import it_petrocchi
from test_words import uncounted

LONGEST = 9


def table(printed, wiki):
    known, shown, total = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter), collections.Counter()
    ends = lambda w: [w[-k:] for k in range(2, min(LONGEST, len(w) - 1) + 1)] if w[-1] in it_petrocchi.VL else []
    for w, st in printed.items():
        for s in ends(w):
            known[s][st] += 1
    for w, st in wiki.items():
        for s in ends(w) if w not in printed else ():
            total[s] += 1
            if st is not None:
                shown[s][st] += 1
    t = {}
    for s in sorted(set(known) | set(total), key=lambda s: (len(s), s)):
        st = None
        if sum(known[s].values()) >= 2:
            c = known[s] + shown[s]
            best = min(c, key=lambda x: (-c[x], x))
            if c[best] >= 0.75 * sum(c.values()):
                st = best
        elif total[s] >= 4:
            st = next((x for x in sorted(shown[s]) if shown[s][x] >= 0.3 * total[s]), None)
        shorter = next((t[s[i:]] for i in range(1, len(s) - 1) if s[i:] in t), None)
        if st is not None and st != shorter:
            t[s] = st
    return t


if __name__ == "__main__":
    wiki = {}
    for line in open("it_lex.tsv", encoding="utf8"):
        w, st = line.split("\t")[:2]
        if not uncounted(w):
            wiki[w] = None if st == "-" else int(st)
    t = table({w: x[0] for w, x in it_petrocchi.words(sys.argv[1]).items()}, wiki)
    with open(sys.argv[2] if len(sys.argv) > 2 else "it_suffix.tsv", "w", encoding="utf8") as f:
        f.writelines(f"{s}\t{st}\n" for s, st in sorted(t.items()))
