#!/usr/bin/env python3
"""data/ja_readings.tsv: words that the dictionary route of Open JTalk cuts in two or reads another way, with the reading and accent of UniDic.

Input: lines "word<TAB>reading" (katakana, long vowels as ー), chosen by hand from places where the engine and UniDic disagree. A word is
kept only if UniDic 2.1.2 (BSD licence, The UniDic Consortium), as packaged in unidic-lite, has it as one word with that reading.

    uv run --with unidic-lite --with mecab-python3 python tools/ja_readings.py WORDS.tsv > data/ja_readings.tsv
"""
import csv
import sys

import MeCab
import unidic_lite

tagger = MeCab.Tagger("-r /dev/null -d " + unidic_lite.DICDIR)


def entries(word):
    """(part of speech, reading, accents) of every entry of UniDic that is the whole word"""
    lattice = MeCab.Lattice()
    lattice.set_request_type(MeCab.MECAB_NBEST)
    lattice.set_sentence(word)
    tagger.parse(lattice)
    for _ in range(300):
        node = lattice.bos_node().next
        if node.surface == word:
            f = next(csv.reader([node.feature]))
            if len(f) > 23:
                yield f[0], f[9], f[23]
        if not lattice.next():
            break


print("# Words that the dictionary route cuts in two or reads another way: word, reading, accent (- : a word that is inflected, the accent is that of the dictionary); UniDic 2.1.2 (BSD licence, The UniDic Consortium); made by tools/ja_readings.py.")
for line in sorted(set(open(sys.argv[1], encoding="utf8"))):
    word, reading = line.rstrip("\n").split("\t")
    found = [(p, a) for p, r, a in entries(word) if r == reading]
    if not found:
        print("not in UniDic:", word, reading, file=sys.stderr)
        continue
    pos, accent = found[0]
    accent = accent.replace("/", ",").split(",")[0]
    print(word, reading, accent if pos in ("名詞", "形状詞", "代名詞", "副詞") and accent.isdigit() else "-", sep="\t")
