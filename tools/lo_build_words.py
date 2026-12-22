"""Build data/lo_words.txt, the word list of the Lao segmenter (src/lo.rs), from ICU's laodict.txt
(https://github.com/unicode-org/icu, icu4c/source/data/brkitr/dictionaries; Lao word list by Brian Eugene Wilson and
Robert Martin Campbell, BSD licence, see NOTICE). Entries that are only a letter are dropped; ten words to a line.

    uv run --no-project python -I tools/lo_build_words.py laodict.txt > data/lo_words.txt
"""
import re
import sys

LAO = re.compile("[\u0e81-\u0ecd\u0edc\u0edd]{2,}")


def clean(w):
    w = w.replace("\u0ead\u0ecd\u0eb2", "\u0ead\u0eb3").replace("\u0eab\u0e99", "\u0edc").replace("\u0eab\u0ea1", "\u0edd")
    w = re.sub("\u0ecd([\u0ec8-\u0ecb]?)\u0eb2", "\\1\u0eb3", w)
    return re.sub("([\u0ec8-\u0ecb])([\u0eb1\u0eb4-\u0eb9\u0ebb\u0ecd])", "\\2\\1", w)


words = set()
for line in open(sys.argv[1], encoding="utf-8-sig"):
    w = line.strip()
    if LAO.fullmatch(w) and "\u0ec6" not in w and "\u0eaf" not in w and "\u0ecc" not in w:
        words.add(clean(w))
ws = sorted(words)
for i in range(0, len(ws), 10):
    print(" ".join(ws[i : i + 10]))
