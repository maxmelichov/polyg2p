# /// script
# requires-python = ">=3.9"
# dependencies = ["wordfreq[cjk]"]
# ///
"""Tagalog stress and final glottal stop against Wiktionary's phonemic transcriptions.

GOLD is a TSV `word TAB ipa|ipa...` with `ˈ` right before the stressed vowel (built from the kaikki.org Tagalog
extract, CC BY-SA, evaluation only; split by sha256(word) % 5, bucket 0 = test). Prints, uniform and
weighted by word frequency: phones (the broad collapse of collapse_tl.py), stress position, final glottal stop, all three.

usage: tl_stress_eval.py GOLD [--cli g2p] [--show N]
"""
import argparse, os, re, subprocess, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import collapse_tl

VOWEL = "[aeiouɐəɪʊɛɔ]"


def split(p):
    p = p.replace("ˌ", "").replace(" ", "")
    i = p.rfind("ˈ")
    n = len(re.findall(VOWEL, p[i + 1:])) - 1 if i >= 0 else -1
    if i < 0 and len(re.findall(VOWEL, p)) == 1:
        n = 0  # an unstressed monosyllable has nothing to get wrong
    p = p.replace("ʧ", "tʃ").replace("ʤ", "dʒ").replace("ʦ", "ts")
    q = collapse_tl.collapse(collapse_tl.collapse_raw(p))
    return q, n, p.endswith("ʔ")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("gold")
    ap.add_argument("--cli", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "release", "g2p"))
    ap.add_argument("--show", type=int, default=0)
    a = ap.parse_args()
    gold = {}
    for l in open(a.gold, encoding="utf8"):
        w, p = l.rstrip("\n").split("\t")
        if w[0].islower() or w[0] == "'":  # proper names are not scored
            g = [split(x) for x in p.split("|")]
            g = [x for x in g if x[1] >= 0]
            if g:
                gold[w] = g
    words = sorted(gold)
    out = subprocess.run([a.cli, "tl"], input="\n".join(words) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")
    from wordfreq import word_frequency
    for name, wt in (("uniform", lambda w: 1.0), ("frequency-weighted", lambda w: word_frequency(w, "fil"))):
        t = [0.0] * 5
        bad = []
        for w, o in zip(words, out):
            x, f = split(o), wt(w)
            hit = [any(x[i] == g[i] for g in gold[w]) for i in range(3)] + [x in gold[w]]
            t[4] += f
            for i, h in enumerate(hit):
                t[i] += f * h
            if not hit[3]:
                bad.append((f, w, o, gold[w][:2]))
        print(f"{name}: {len(words)} words  phones {t[0]/t[4]:.1%}  stress {t[1]/t[4]:.1%}  final glottal {t[2]/t[4]:.1%}  all {t[3]/t[4]:.1%}")
    for b in sorted(bad, key=lambda b: -b[0])[: a.show]:
        print("  ", *b[1:])


if __name__ == "__main__":
    main()
