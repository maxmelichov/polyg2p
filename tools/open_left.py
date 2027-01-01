"""Learns data/{it,pt,pt_pt}_open_left.tsv: endings with the letters before the stressed vowel that decide open or closed e and o.

    uv run tools/open_left.py it|pt|pt-pt OUT.tsv      (POLYG2P_SRC: the folder with the WikiPron files)

Open or closed comes from WikiPron, test words left out unless tools/count_tables.py counts the table that ships; what polyg2p says without the table comes from its own test build
(`without_the_table` in src/endings.rs). From short endings to long ones, an ending goes in when at least 3 words have it, 70 percent of them
agree and it mends at least 2 more words than it breaks. Words that WikiPron and polyg2p stress on different letters are left out.
"""
import collections
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.environ.get("POLYG2P_SRC", os.path.join(HERE, "..", "sources"))
sys.path.insert(0, HERE)
from test_words import uncounted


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


def italian():
    """word -> (letter index of the stress or None, open), from tools/it_stress.py"""
    out = {}
    with tempfile.TemporaryDirectory() as d:
        subprocess.run([sys.executable, os.path.join(HERE, "it_stress.py")], cwd=d, check=True, env=dict(os.environ, POLYG2P_SRC=os.path.abspath(SRC)), stderr=subprocess.DEVNULL)
        for line in open(os.path.join(d, "it_lex.tsv"), encoding="utf8"):
            w, st, op, _ = line.rstrip("\n").split("\t")
            if op != "-" and not uncounted(w):
                v = [i for i, c in enumerate(w.lower()) if c in "aeiouàèéìòóùíú"]
                out[w.lower()] = (None if st == "-" else v[len(v) - 1 - int(st)], op == "o")
    return out


def portuguese(name):
    from pt_open import nuclei, qualities, stress
    out = {}
    for w, c in qualities(os.path.join(SRC, name)).items():
        if c[True] != c[False]:
            n = nuclei(w)
            out[w] = (n[stress(w, n)][0], c[True] > c[False])
    return out


def main():
    lang, out = sys.argv[1:3]
    gold = italian() if lang == "it" else portuguese("por_latn_po_broad.tsv" if lang == "pt-pt" else "por_latn_bz_broad.tsv")
    with tempfile.TemporaryDirectory() as d:
        words, built = os.path.join(d, "words"), os.path.join(d, "built")
        with open(words, "w", encoding="utf8") as f:
            f.write("\n".join(sorted(gold)))
        env = dict(os.environ, OPEN_LEFT_LANG=lang, OPEN_LEFT_WORDS=words, OPEN_LEFT_OUT=built)
        subprocess.run(["cargo", "test", "--release", "--lib", "without_the_table", "--", "--ignored"], cwd=os.path.join(HERE, ".."), env=env, check=True, stdout=subprocess.DEVNULL)
        rows = [l.rstrip("\n").split("\t") for l in open(built, encoding="utf8")]
    rules = learn([(w, int(at), gold[w][1], o == "1") for w, at, o in rows if gold[w][0] in (None, int(at))])
    with open(out, "w", encoding="utf8") as f:
        f.write(f"# endings with the letters before the stressed vowel (a capital) that decide open (1) or closed (0) e and o, against the endings of {'it' if lang == 'it' else 'pt'}_open.tsv; the longest one wins\n")
        f.writelines(f"{e}\t{int(o)}\n" for e, o in sorted(rules.items()))


if __name__ == "__main__":
    main()
