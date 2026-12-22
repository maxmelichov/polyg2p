"""Builds data/km_lex.tsv, the Khmer word list with pronunciations (src/km.rs), from Google's Khmer lexicon.

source: https://github.com/google/language-resources, km/data/lexicon.tsv ((c) 2018 Google Inc., CC BY 4.0, see NOTICE)
Changes: only the Khmer-script entries, the first pronunciation of each, syllable dots dropped, and the notation of
src/km.rs: long vowels with ː, the short diphthongs ĕə ŏə ŭə, eː ou əɨ (first series) against ei oː əː (second series)
where the source has one symbol for both, the release of a stop before a consonant (kʰl), and ʔ for a final k after
a ɑ ɔ and the falling diphthongs.

usage: uv run tools/km_lex.py lexicon.tsv > data/km_lex.tsv
"""
import re, sys, unicodedata

WEAK = set("ងញនមយរលវ")
FIRST = set("កខចឆដឋណតថបផសហឡអឝឞ")
GROUP = re.compile("[ក-អ](?:្[ក-អ])*[ា-៑៝]*|[ឣ-ឳ][ា-៑]*")
VOWELS = sorted("ɨɨ ɨə iə ie ii uə uu ee əə oo aə ae ao aa ɛɛ ɛə ea oa ɑɑ ɔɔ i ɨ u e ə o ɛ a ɔ ɑ".split(), key=len, reverse=True)
PLAIN = {"ɨɨ": "ɨː", "ie": "iə", "ii": "iː", "uu": "uː", "aa": "aː", "ɛɛ": "ɛː", "ɛə": "ɛː", "ea": "ĕə", "oa": "ŏə", "ɑɑ": "ɑː", "ɔɔ": "ɔː"}


def canon(w):
    """One order for the signs of a letter group, as `canon` in src/km.rs."""

    def one(m):
        g = m[0]
        subs = re.findall("\u17d2[\u1780-\u17b3]", g)
        rest = re.sub("\u17d2[\u1780-\u17b3]", "", g[1:])
        rank = lambda c: 0 if c in "\u17c9\u17ca" else 1 if "\u17b6" <= c <= "\u17c5" else 2
        rest = "".join(sorted(rest, key=rank)).replace("\u17c1\u17b8", "\u17be").replace("\u17c1\u17b6", "\u17c4")
        return g[0] + "".join(sorted(subs, key=lambda x: x[1] == "\u179a")) + rest

    return re.sub("[\u1780-\u17b3](?:\u17d2[\u1780-\u17b3]|[\u17b6-\u17d1\u17dd])*", one, w)


def series(w):
    """The series of each letter group that has a vowel of two values, keyed by the vowel sign, in order."""
    out = {"េ": [], "o": [], "ឺ": [], "ុ": []}
    prev = 1
    for g in GROUP.findall(w):
        cs = [c for c in g if "ក" <= c <= "អ"]
        strong = [c for c in cs if c not in WEAK]
        s = 1 if "៉" in g else 2 if "៊" in g else (1 if strong[-1] in FIRST else 2) if strong else 2
        if "េ" in g:
            out["េ"].append(s)
        if "ូ" in g or "ោ" in g:
            # ូ is ou / uː, ោ is ao / oː: a written oo is the first-series ូ or the second-series ោ
            out["o"].append(1 if "ូ" in g else 2)
        if "ឺ" in g or "ើ" in g:
            out["ឺ"].append(1 if "ឺ" in g else 2)
        prev = s
    return out


def convert(w, p):
    phones = p.split()
    ser = series(w)
    take = lambda k, d: ser[k].pop(0) if ser[k] else d
    out = []
    n = len(phones)
    for i, x in enumerate(phones):
        nxt = phones[i + 1] if i + 1 < n else "."
        if x == ".":
            continue
        if x in VOWELS:
            if x == "ee":
                x = "ei" if take("េ", 2) == 1 else "eː"
            elif x == "oo":
                x = "ou" if take("o", 1) == 1 else "oː"
            elif x == "əə":
                x = "əɨ" if take("ឺ", 2) == 1 else "əː"
            elif x == "u" and nxt not in ("p", "m", "ʔ", ".", "h") and "ុ" not in w:
                x = "ŭə"
            elif x == "e" and nxt == "j":
                x = "ɨ"
            else:
                x = PLAIN.get(x, x)
            out.append(x)
        else:
            nextv = nxt in VOWELS
            asp = len(x) == 2 and x[1] == "h"
            if asp:
                x = x[0] + "ʰ"
            elif x in "kptc" and not nextv and nxt not in (".", "r", "s", "h", "ɗ", "ɓ"):
                x += "ʰ"
            elif x == "k" and nxt == "." and out and (out[-1][-1] in "aɑɔ" or out[-1] in ("aː", "ɑː", "ɔː", "iə", "uə", "ɨə", "ĕə", "ŭə")):
                x = "ʔ"
            elif x == "w" and nextv:
                x = "ʋ"
            elif x == "g":
                x = "ɡ"
            out.append(x)
    return "".join(out)


def main():
    seen = {}
    for line in open(sys.argv[1], encoding="utf-8"):
        c = line.rstrip("\n").split("\t")
        if len(c) < 2 or line.startswith("#"):
            continue
        w = unicodedata.normalize("NFC", c[0]).replace("​", "")
        if re.fullmatch("[ក-៓៝]+", w) and c[1].strip():
            seen.setdefault(w, convert(w, c[1]))
    for w in sorted(seen):
        print(w + "\t" + seen[w])


if __name__ == "__main__":
    main()
