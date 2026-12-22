# /// script
# requires-python = ">=3.9"
# ///
"""Build data/ko_hanja.txt: the Sino-Korean reading of each Chinese character, one line per syllable: the syllable, then its characters.

Source: kHangul in Unihan_Readings.txt (Unicode License v3, https://www.unicode.org/license.txt). A character with several
readings keeps the one marked E (the 1,800 characters taught at school); without such a mark the form with ㄹ or ㄴ before the
initial-sound law (src/ko.rs applies the law at the start of a word), then the first one listed.

usage: build_ko_hanja.py Unihan_Readings.txt > data/ko_hanja.txt
"""
import sys
from collections import defaultdict

INITIAL = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ"


def initial(s):
    return INITIAL[(ord(s) - 0xAC00) // 588]


by = defaultdict(list)
for line in open(sys.argv[1], encoding="utf8"):
    f = line.rstrip("\n").split("\t")
    if len(f) != 3 or f[1] != "kHangul":
        continue
    r = [x.split(":") for x in f[2].split()]
    best = next((s for s, m in r if "E" in m), None)
    if best is None:
        # 羅 나 / 라: the same syllable but for its first consonant
        rest = lambda s: (ord(s) - 0xAC00) % 588
        best = next((s for i in "ㄹㄴ" for s, _ in r if initial(s) == i and any(t != s and initial(t) in "ㄴㅇ" for t, _ in r)), r[0][0])
    by[best].append(chr(int(f[0][2:], 16)))
for s in sorted(by):
    print(s + "".join(sorted(by[s])))
