#!/usr/bin/env python3
"""data/ja_accents.tsv: words whose accent in the dictionary of Open JTalk is none of those that UniDic lists for the same word and reading.

The words are those of Japanese sentences of Tatoeba and of the list of wordfreq (they choose the words only). Accents: UniDic 2.1.2
(BSD licence, The UniDic Consortium) as packaged in unidic-lite. Short kana words, which are several words each, are left out.

    uv run --with fugashi --with unidic-lite --with 'wordfreq[cjk]' python tools/ja_accents.py G2P JA_DATA_DIR SENTENCES.txt > data/ja_accents.tsv
G2P: a binary from before the table (`g2p ja-morphs` prints the entries of the dictionary, which the table does not change).
"""
import re
import subprocess
import sys

import fugashi
from wordfreq import top_n_list

G2P, DATA, SENTENCES = sys.argv[1:4]
KINDS = {"名詞": ("名詞", "形状詞", "代名詞", "副詞", "接尾辞"), "動詞": ("動詞",), "形容詞": ("形容詞",), "副詞": ("副詞", "名詞", "形状詞", "感動詞"),
         "連体詞": ("連体詞",), "接続詞": ("接続詞",), "感動詞": ("感動詞",)}


def morphs(lines):
    out = subprocess.run([G2P, "ja-morphs", "--data", DATA], input="\n".join(lines) + "\n", capture_output=True, text=True, check=True).stdout
    for line in out.split("\n"):
        yield [(m.split("/", 1)[0], m.split("/", 1)[1].split(",")) for m in line.split("\t") if "/" in m]


text = [l for l in open(SENTENCES, encoding="utf8").read().split("\n") + top_n_list("ja", 60000) if l.strip()]
words = set()
for line in morphs(text):
    for s, f in line:
        if len(f) > 10 and f[0] in KINDS and f[1] not in ("接尾", "非自立", "数"):
            words.add(f[6] if f[0] in ("動詞", "形容詞") else s)
words = sorted(words)
# Adverbs of four morae and more take the first accent that UniDic lists for the adverb, also where ours is another one of the list.
ADVERBS = ["いっぱい\tイッパイ\t1\t0", "とうとう\tトートー\t0\t1", "あくまで\tアクマデ\t2\t1", "沢山\tタクサン\t3\t0", "せっかく\tセッカク\t4\t0", "折角\tセッカク\t4\t0",
           "いささか\tイササカ\t2\t0", "くれぐれ\tクレグレ\t2\t3", "いまさら\tイマサラ\t1\t0", "案外\tアンガイ\t1\t0"]
tagger = fugashi.Tagger()
print("# Words whose accent in the dictionary of Open JTalk is none of those of UniDic: word, reading, accent there, first accent of UniDic 2.1.2 (BSD licence, The UniDic Consortium); made by tools/ja_accents.py.")
for w, ms in zip(words, morphs(words)):
    if len(ms) != 1 or ms[0][0] != w or len(ms[0][1]) < 11 or not re.fullmatch(r"\d+/\d+", ms[0][1][9]):
        continue
    if re.fullmatch("[ぁ-んー]{1,3}|[ァ-ヶー]{1,2}|[Ａ-Ｚａ-ｚ]", w):
        continue
    kind, pron, (acc, morae) = ms[0][1][0], ms[0][1][8].replace("’", ""), map(int, ms[0][1][9].split("/"))
    x = list(tagger(w))
    if len(x) != 1 or x[0].surface != w or x[0].feature.pos1 not in KINDS.get(kind, ()) or x[0].feature.pron != pron:
        continue
    listed = [int(a) for a in re.split("[,/]", x[0].feature.aType or "") if a.isdigit()]
    if w not in {"たくさん", *(a.split("\t")[0] for a in ADVERBS)} and listed and acc not in listed and listed[0] <= morae:
        print(w, pron, acc, listed[0], sep="\t")
print("\n".join(ADVERBS))
