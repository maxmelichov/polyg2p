"""What changed between two builds on the most frequent words of a language, the place of the stress included.

usage: reading_changes.py LANG OLD_G2P NEW_G2P [--old-data DIR] [--new-data DIR] [--top 30000] [--ref FILE]... [--show N] [--max-worse N]

eval_acc.py takes the stress marks off before it compares, so a word whose stress moves to a wrong syllable costs nothing there. This
tool compares the readings as they are. Every changed word is

  better   the new reading agrees with a reference and the old one does not
  worse    the other way round
  both     both agree (the references differ, or the change is one they do not write)
  neither  a reference has the word and none of the two agrees
  no ref   no reference has the word

A reference is a file of lines word<TAB>reading; the reading is IPA with the stress mark (compared: the stressed vowel, open or closed,
and the number of vowels after it), IPA without it (compared: all segments, after the fold of eval_acc.py), or a number (vowels after the
stressed one). Files may differ in kind. Counts are by word and by frequency (share of all running words). Test words
(tools/test_words.py) are left out. --max-worse N ends with status 1 when more than N words got worse.
"""
# /// script
# requires-python = ">=3.10"
# dependencies = ["wordfreq", "phonemizer", "espeakng-loader"]
# ///
import argparse, collections, os, re, subprocess, sys, unicodedata

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import eval_acc as E
from test_words import is_test
from wordfreq import top_n_list, word_frequency

VOWELS = "aeiouyɛɔɪʊɐæøœəɨʉʏɑɒʌɜɵɯ"
SAME = str.maketrans({"ɪ": "i", "ʊ": "u", "j": "i", "w": "u", "ɐ": "a", "æ": "a", "ɑ": "a", "ɨ": "ə", "y": "i"})


def after_stress(p, glides):
    """(stressed vowel, number of vowels after it); None without a stress mark"""
    p = unicodedata.normalize("NFD", p)
    if "ˈ" not in p:
        return None
    t = p[p.rindex("ˈ") + 1 :]
    if not glides:
        t = re.sub("[" + VOWELS + "][\u0311\u032f]", "", t)
    m = re.search("[" + VOWELS + "]", t)
    if not m:
        return None
    return t[m.start()].translate(SAME), len(re.findall("[" + VOWELS + ("jw" if glides else "") + "]", t[m.end() :]))


def agrees(p, refs, lang):
    """True or False: one of the readings `refs` of a reference is p"""
    for r in refs:
        if r.isdigit():
            a = after_stress(p, False)
            ok = a is not None and a[1] == int(r)
        elif "ˈ" in r:
            ok = after_stress(p, True) == after_stress(r, True)
        else:
            ok = E.collapse(p, lang) == E.collapse(r, lang)
        if ok:
            return True
    return False


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("lang"), ap.add_argument("old"), ap.add_argument("new")
    ap.add_argument("--old-data"), ap.add_argument("--new-data")
    ap.add_argument("--top", type=int, default=30000)
    ap.add_argument("--ref", action="append", default=[])
    ap.add_argument("--show", type=int, default=40)
    ap.add_argument("--max-worse", type=int)
    a = ap.parse_args()
    lang = {"pt-pt": "ptpt"}.get(a.lang, a.lang)
    wl = a.lang.split("-")[0]
    ws = [w for w in top_n_list(wl, a.top) if not is_test(w) and any(c.isalpha() for c in w) and not any(c.isdigit() for c in w)]
    refs = []
    for f in a.ref:
        d = collections.defaultdict(set)
        for line in open(f, encoding="utf8"):
            x = line.rstrip("\n").split("\t")
            if len(x) > 1 and not is_test(x[0]):
                d[unicodedata.normalize("NFC", x[0])].update(x[1].split(",") if x[1][:1].isdigit() else [x[1]])
        refs.append(d)

    def say(b, data):
        r = subprocess.run([b, a.lang] + (["--data", data] if data else []), input="\n".join(ws) + "\n", text=True, capture_output=True, check=True)
        out = r.stdout.split("\n")[: len(ws)]
        assert len(out) == len(ws)
        return out

    kinds = collections.defaultdict(list)
    for w, o, n in zip(ws, say(a.old, a.old_data), say(a.new, a.new_data)):
        if o == n:
            continue
        # each reference has one voice: one file may know the stress, another only the vowels
        votes = [(agrees(o, d[w], lang), agrees(n, d[w], lang)) for d in refs if w in d]
        up, down = sum(n and not o for o, n in votes), sum(o and not n for o, n in votes)
        k = "no ref" if not votes else "better" if up > down else "worse" if down > up else "both" if any(o and n for o, n in votes) else "neither"
        kinds[k].append((w, o, n))
    f = lambda x: sum(word_frequency(w, wl) for w, *_ in x)
    print(f"{a.lang}: {sum(map(len, kinds.values()))} of {len(ws)} words changed; " + ", ".join(f"{k} {len(kinds[k])} ({f(kinds[k]):.3%})" for k in ("better", "worse", "both", "neither", "no ref")))
    for k in ("worse", "neither", "no ref", "better"):
        if a.show and kinds[k]:
            print(f"  {k}: " + "; ".join(f"{w} {o} > {n}" for w, o, n in kinds[k][: a.show]))
    if a.max_worse is not None and len(kinds["worse"]) > a.max_worse:
        sys.exit(1)


if __name__ == "__main__":
    main()
