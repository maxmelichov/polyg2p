# /// script
# requires-python = ">=3.9"
# dependencies = ["phonemizer", "espeakng-loader", "wordfreq[cjk]"]
# ///
"""Stress accuracy of polyg2p vs espeak-ng for bg, hr, sr, bs, lt, mk, on a list of words with a known stress.

usage: eval_stress.py LANG LIST.tsv [--split dev|test] [--gold WIKIPRON.tsv] [--freq CODE] [--no-espeak]

LIST lines: `[split <TAB>] word <TAB> stressed syllable(s), from 0, comma-separated [<TAB> count ...]`. With `--gold`
a second line scores whole words with stress counted: the segments must match a WikiPron pronunciation (through
`tools/collapse_<lang>.py`) and the stress must be on the right syllable. One-syllable words are left out.
"""
import argparse
import collections
import os
import re
import sys
import unicodedata

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import eval_acc  # noqa: E402
from test_words import need_held_out


NUC = "aeiouɐəɤɛɔɪʊæɑ"


def stressed_index(p, lang):
    """Index of the syllable after `ˈ` in a phoneme string, or None."""
    p = unicodedata.normalize("NFD", p).replace("ˌ", "").replace("͡", "")
    i = p.find("ˈ")
    if i < 0:
        return None
    head = p[:i].replace("ː", "")
    if lang == "lt":
        # diphthongs are one syllable; espeak writes ei as eɪ, ė as ee
        head = re.sub(r"ai|au|ei|eɪ|ɛi|eu|ɛu|ui|ie|uo|ee", "a", head)
    return len(re.findall(rf"[{NUC}]|[rɾɹlnm]̩" if lang != "lt" else rf"[{NUC}]", head))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("lang")
    ap.add_argument("list")
    ap.add_argument("--split")
    ap.add_argument("--gold")
    ap.add_argument("--freq", help="wordfreq code: also a frequency-weighted score")
    ap.add_argument("--data")
    ap.add_argument("--no-espeak", action="store_true")
    ap.add_argument("--show", type=int, default=0)
    a = ap.parse_args()
    if a.split == "test":
        need_held_out(eval_acc.CLI, a.lang)
    want, cnt = {}, collections.Counter()
    for line in open(a.list, encoding="utf8"):
        f = line.rstrip("\n").split("\t")
        if f[0] in ("dev", "test"):
            if a.split and f[0] != a.split:
                continue
            f = f[1:]
        want.setdefault(f[0], set()).update(int(x) for x in f[1].split(","))
        cnt[f[0]] += 1
    n_syl = eval_nuclei(a.lang)
    words = [w for w in want if n_syl(w) > 1]
    gold = collections.defaultdict(set)
    if a.gold:
        for line in open(a.gold, encoding="utf8"):
            w, p = line.rstrip("\n").split("\t")
            gold[unicodedata.normalize("NFC", w)].add(eval_acc.collapse(p, a.lang))
    freq = {w: 1.0 for w in words}
    if a.freq:
        from wordfreq import word_frequency
        freq = {w: word_frequency(w, a.freq) for w in words}
    systems = [("polyg2p", eval_acc.ours(words, a.lang, a.data))]
    if not a.no_espeak:
        eval_acc.ESPEAK.update({"mk": "mk", "sr": "sr", "bs": "bs"})
        systems.append(("espeak", eval_acc.espeak(words, a.lang)))
    both = [w for w in words if w in gold]
    print(f"[{a.lang}] {len(words)} words of two or more syllables" + (f", {len(both)} also in {os.path.basename(a.gold)}" if a.gold else ""))
    for name, out in systems:
        p = dict(zip(words, out))
        hit = {w: stressed_index(p[w], a.lang) in want[w] for w in words}
        msg = f"  {name:8}: stress {sum(hit.values()) / len(words):.1%}"
        if a.freq:
            msg += f"  frequency-weighted {sum(freq[w] for w in words if hit[w]) / sum(freq.values()):.1%}"
        if both:
            seg = {w: eval_acc.collapse(p[w], a.lang) in gold[w] for w in both}
            msg += f"  | segments {sum(seg.values()) / len(both):.1%}  whole word with stress {sum(seg[w] and hit[w] for w in both) / len(both):.1%}"
        print(msg)
        if a.show and name == "polyg2p":
            bad = sorted((w for w in words if not hit[w]), key=lambda w: -freq[w])[: a.show]
            print("   ", "  ".join(f"{w} {p[w]} {sorted(want[w])}" for w in bad))


def eval_nuclei(lang):
    """Number of syllables of a spelling."""
    if lang in ("bg", "mk"):
        return lambda w: len(re.findall("[аеиоуъюя]", w))
    if lang == "lt":
        return lambda w: len(re.findall("[aąeęėiįyouųū]+", re.sub("i(?=[aouąųū])", "", w)))
    return lambda w: len(re.findall("[aeiouаеиоу]", w))


if __name__ == "__main__":
    main()
