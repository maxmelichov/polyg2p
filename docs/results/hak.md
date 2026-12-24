# Hakka (`hak`)

Read in the speech of Northern Sixian (Miaoli, Taiwan), from Pha̍k-fa-sṳ or from Chinese characters, simplified or traditional.

Rule file `data/rules/hak.rules`: Pha̍k-fa-sṳ in the Taiwanese form, tones of the Northern Sixian dialect, with the sandhi of the dark level tone inside a hyphenated
word; the suffix é is low after ˧˩ and after the low stopped tone (`piáng-é` ˧˩ ˩, `thiet-é` ˨ ˩). ng is ɲ and ch chh s are alveolo-palatal before i; oa oe are ua ue (`koet` kuet̚); finals p t k unreleased; m n ng alone are syllabic. Numbers to 100 million.

Sources: Wikipedia "Pha̍k-fa-sṳ", "Sixian dialect"; Wiktionary for number words and for %; for the tones between syllables 臺灣四縣腔、海陸腔客家語的連讀變調 (dictionary of the Ministry
of Education, https://hakkadict.moe.edu.tw/static/resource/語音/107_015_臺灣四縣腔、海陸腔客家語的連讀變調.pdf), which confirms the first rule and gives the second.

## Chinese characters

`src/romanised.rs` turns the characters into Pha̍k-fa-sṳ, words joined by hyphens, and the rule file reads that. `data/hak_han.tsv` (`tools/build_romanised.py`, 162 kB) has

* 7,766 words, taken first, the longest match: the vocabulary lists of the Hakka Affairs Council for its proficiency test (客家委員會各年度認證教材詞彙及音檔, https://data.gov.tw/dataset/176002,
  Open Government Data License 1.0), Sixian column, from the official spelling;
* 2,931 rows for characters (`[list]`): the reading that most words of the same lists have, one for each Mandarin reading of the character (行 `hàng`, `hòng`). Between readings of one or two
  words 《汉语方音字汇》 (Peking University 1962, lexibank/beidazihui, CC BY 4.0) decides;
* 795 rows for characters outside the lists (`[book]`): the Meixian reading of that book turned into Sixian by the rime, onset and tone class that the characters in both have;
* 2,260 rows of inferred readings (`[inferred]`): Meixian by the Middle Chinese class (廣韻, CC0) and the Mandarin reading, then into Sixian.

The numbers are the lines of the shipped file in each section. A second Mandarin reading has a line only where the Hakka reading differs from the first one, so 5,883 characters have 5,986 lines.

The Mandarin lexicon (`zh.lex`, needed) cuts the rest of the text into words and tells the readings of a character apart. Words of standard Chinese are not translated: 的 is `tit`, not the
particle ke. 嘅 is read as 个 and 唔 as 毋.

A character in none of these is left out and named, never read as Mandarin: `G2p::unread` (`unread` in Python, which also warns), a message of `g2p` on standard error.
`--text` writes only the numbers in the Latin orthography and leaves the characters as they are.

## Accuracy (2026-12-24)

**The rule file alone is not measured.** For characters: share of the characters whose reading in the sentence is one that the reference has for the character. In the column "in its word" the word is in
Wiktionary and the syllable must be that of the word. References, for checking only: Wiktionary (Sixian) and the table 臺灣四縣腔 of 漢字音典 (from the dictionary of the Ministry of Education, which
follows the same official spelling as the lists, so it is not independent of them). Texts: 78 articles of the Hakka Wikipedia with characters (5,200), the Universal Declaration of Human Rights in Hakka (2,600) and
articles of the Chinese Wikipedia (105,000).

| text | in its word | Wiktionary | 漢字音典 | without a reading |
|---|---|---|---|---|
| Hakka Wikipedia, half of the characters, first scoring | 94.8% | **94.1%** | **85.7%** | 1.0% |
| Declaration, half of the characters, first scoring | 96.6% | **95.3%** | **91.5%** | 0.1% |
| Chinese Wikipedia, half of the characters, first scoring | 94.7% | **96.2%** | **90.0%** | 1.1% |
| Hakka Wikipedia, all, as shipped (development figure) | 94.6% | 97.6% | 94.9% | 0.7% |
| Declaration, all, as shipped (development figure) | 96.8% | 99.2% | 93.6% | 0.3% |
| Chinese Wikipedia, all, as shipped (development figure) | 95.1% | 98.1% | 94.7% | 0.9% |

The halves are by character (sha256 of the character, odd). The first three rows were scored once, with rules made on the other half, and belong to the tables before the last changes. **No half is unseen any more**: after that
scoring its errors were looked at, it was scored again several times, and three things changed: words that do
not tell the Mandarin reading count for the first one (係 `he` had the reading of 系 in the book), 唔 is 毋, and in eight characters (套 婴 悠 抄 桑 橙 营 蓬) the reading of the book, which both references have, stands against the one
word of the lists. So every figure for the shipped tables is a development figure. The program and the script that scored give the same phonemes for all 915 pieces of text of the first two texts.

By character, each once (the same half, as shipped, Wiktionary; development figure): lists 94.7%, book 78.9%, inferred 65.6%. Only inferred readings with at least half of
the votes of the correspondence are kept. On characters held out this kept 80% of them, 65% right; all of them would be 56% right.

Why the inferred readings stay: they are 1 to 2% of running text, often in names (澳 萨 菲 浦). In the three texts 78% of their 1,334 occurrences are right (Wiktionary; development figure) and another 19% have two of initial, rime and tone right (档 `tông` for `tong`). Left out, the
syllable is lost each time and the name with it. Which readings are inferred can only be seen in the `[inferred]` section of the table. For Fuzhou the same method was right for 8 of 21 characters, so it is not used there.

## Known gaps

* A character has one reading for each Mandarin reading; Hakka often has a literary and a colloquial one (a character outside the word list gets the one that is more frequent in the lists).
* Characters without a reading. Of the 1,000 most frequent characters of standard Chinese six have none: 她 什 怎 吗 咱 尔; 您 is not much rarer. So 她是我的朋友 loses its subject and 什么 and 怎么 their first syllable. Hakka has
  other words for them (佢 "he, she"); putting those in would be a translation, so they are named and not replaced. In the texts used here 尔 迩 夕 峡 飓 曰 are the most frequent ones. 华 is `và` as in the lists and the dictionary of the Ministry; Wiktionary has `fà`.
* A long entry of the lists (a saying) is one word for the sandhi.
* Texts in the older Chinese form of the orthography get Taiwanese tone values. The Hailu dialect is not covered.
* The numbers from 100 follow single entries (yit-pak, yit-chhiên, yit-van); the use of lióng for two before a unit is not modelled.
* Not modelled, from the same paper: a tripled word (黃黃黃) has a rising first syllable when its tone is ˩.
