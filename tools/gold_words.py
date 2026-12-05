"""Write the gold headwords that fully match a regex, one per line (input for `eval_acc.py --words`).

usage: gold_words.py sources/kor_hang_narrow.tsv '[가-힣]+' > words.txt
"""
import re
import sys
import unicodedata

pat = re.compile(sys.argv[2])
seen = set()
for line in open(sys.argv[1], encoding="utf8"):
    w = unicodedata.normalize("NFC", line.split("\t")[0])
    if w not in seen and pat.fullmatch(w):
        seen.add(w)
        print(w)
