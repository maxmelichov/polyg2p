"""Builds data/my_words.txt, the word list of the Burmese segmenter (src/my.rs), from ICU's burmesedict.txt.

source: https://github.com/unicode-org/icu/blob/main/icu4c/source/data/brkitr/dictionaries/burmesedict.txt
        (Myanmar Karen Word Lists, (c) 2013 LeRoy Benjamin Sharon, BSD-style licence, see NOTICE)
Verbs are listed there with the citation ending သည်; the stem is kept instead. Entries longer than six syllables are
phrases that the segmenter puts together from their parts.

usage: uv run tools/my_words.py burmesedict.txt > data/my_words.txt
"""
import re, sys, unicodedata

SYL = re.compile(r"((?<!္)[က-အဿ](?!့?်(?![ျ-ှ])|္)|[ဣ-ဪ၌-၏])")


def main():
    out = set()
    for line in open(sys.argv[1], encoding="utf-8-sig"):
        w = unicodedata.normalize("NFC", line.split("#")[0].strip())
        if not re.fullmatch(r"[က-၏]+", w) or re.search(r"[၀-။]", w):
            continue
        if w.endswith("သည်") and len(w) > 3:
            w = w[:-3]
        n = len(SYL.findall(w))
        # a list entry that ends inside a syllable (မေလ်) or has no letter is noise
        if 1 <= n <= 6 and SYL.match(w):
            out.add(w)
    print("\n".join(sorted(out)))


if __name__ == "__main__":
    main()
