"""Learns data/{it,pt,pt_pt}_open_left.tsv: endings with the letters before the stressed vowel that decide open or closed e and o.

    uv run tools/open_left.py READINGS.tsv BUILT.tsv OUT.tsv

READINGS.tsv: word<TAB>1 or 0, open or closed in the word list (WikiPron), test words left out. BUILT.tsv: word<TAB>index of the stressed
letter<TAB>1 or 0, what polyg2p says without the table. From short endings to long ones, an ending goes in when at least 3 words have it, 70
percent of them agree and it mends at least 2 more words than it breaks. Endings that stand for another stress (-ia, -io) are taken out by hand.
"""
import collections
import sys


def ending(w, at, k):
    return w[len(w) - k:at] + w[at].upper() + w[at + 1:]


def learn(data, least=3, gain=2, pure=0.7, longest=9):
    now, rules = [d[3] for d in data], {}
    for k in range(2, longest + 1):
        groups = collections.defaultdict(list)
        for i, (w, at, _, _) in enumerate(data):
            if len(w) >= k and len(w) - k <= at:
                groups[ending(w, at, k)].append(i)
        for e, ix in groups.items():
            opens = sum(data[i][2] for i in ix)
            label, good = opens * 2 > len(ix), max(opens, len(ix) - opens)
            if len(ix) >= least and good / len(ix) >= pure and good - sum(now[i] == data[i][2] for i in ix) >= gain:
                rules[e] = label
                for i in ix:
                    now[i] = label
    return rules


if __name__ == "__main__":
    gold = {w: o == "1" for w, o in (l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="utf8"))}
    built = [l.rstrip("\n").split("\t") for l in open(sys.argv[2], encoding="utf8")]
    rules = learn([(w, int(at), gold[w], o == "1") for w, at, o in built if w in gold])
    with open(sys.argv[3], "w", encoding="utf8") as f:
        f.writelines(f"{e}\t{int(o)}\n" for e, o in sorted(rules.items()))
