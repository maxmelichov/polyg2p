# Min Dong (`cdo`)

The Fuzhou dialect, from Bàng-uâ-cê or from Chinese characters, simplified or traditional.

Rule file `data/rules/cdo.rules`: Bàng-uâ-cê with the finals in the modern pronunciation. Inside a hyphenated word: tone sandhi for two and three
syllables, the close value of the rime before another syllable, and assimilation of the initial (after a vowel or h: β l ʒ or nothing; after ng: m n ŋ ʒ; none after k).
Numbers to 100 million.

Sources: Wikipedia "Bàng-uâ-cê", "Fuzhou dialect"; Wiktionary for number words.

## Chinese characters

`src/romanised.rs` turns the characters into Bàng-uâ-cê, words joined by hyphens, and the rule file reads that. `data/cdo_han.tsv` (`tools/build_romanised.py`, 92 kB) has

* the index of characters of R. S. Maclay (1824–1907) and C. C. Baldwin (1820–1911), *Dictionary of the Foochow Dialect*, third edition revised by S. H. Leger, Shanghai 1929, as transcribed
  in only3km/ciklinbekin (MIT): 8,017 rows for characters (`[list]`). It is in the spelling that the rule file reads and has 98.6% of the characters of standard Chinese text and 91% of those of the Min Dong Wikipedia;
* 《汉语方音字汇》 (Peking University 1962, lexibank/beidazihui, CC BY 4.0) for 64 characters the index does not have (`[book]`), and for the choice between the readings of the index. For
  the 1,832 characters with one reading in both, tones and initials agree nearly always, so the spelling is that of 1929 where the two agree;
* 266 words: 265 of 《汉语方言词汇》 (1964, lexibank/beidasinitic, CC BY 4.0) with the reading that each character has in the word, and 蜀 `siŏh` "one" when it stands alone (蜀国 `sṳ̆k-guók`).

The numbers are the lines of the shipped file in each section. A second Mandarin reading has a line only where the reading in Fuzhou differs from the first one, so 7,957 characters have 8,081 lines.

**Which reading.** 1,342 characters of the index have several. In order: the reading of the word, when the word is in the list; else the last reading of the book, which is the colloquial one where it marks a
literary one; else the reading that is most regular for the Middle Chinese class and the Mandarin reading of the character. Of a literary and a colloquial reading the literary one belongs to names and learned words and the
colloquial one to everyday words, but no source gives a rule for the single word. The colloquial one was better on the half of the characters used for development (articles of the Min Dong Wikipedia, column "in its word"
below: 91.4%, with the literary one 88.5%).

The Mandarin lexicon (`zh.lex`, needed) cuts the text into words. Words of standard Chinese are not translated: 不 is `bók`, not the negation of the dialect (伓 `n̆g`).

A character in none of the lists is left out and named, never read as Mandarin: `G2p::unread` (`unread` in Python, which also warns), a message of `g2p` on standard error. `--text` writes only the numbers in the Latin orthography and leaves the characters as they are. Readings inferred from the
Middle Chinese class are not used: they were right in 79% of characters of the index held out, but in 8 of 21 characters that are in no list.

## Accuracy (2026-12-24)

**The rule file alone is not measured**; it was checked against the examples of the two articles. For characters: share of the characters whose reading in the sentence is one that the reference has for the character. In the column
"in its word" the word is in Wiktionary and the syllable must be that of the word. References, for checking only: Wiktionary (Bàng-uâ-cê) and the table 福州 of 漢字音典 (from 《福州方言志》; its rimes are compared through the correspondence with the index).
Texts: 164 articles of the Min Dong Wikipedia with characters (13,000 characters) and articles of the Chinese Wikipedia (105,000). No Declaration of Human Rights in characters was found.

| text | in its word | Wiktionary | 漢字音典 | without a reading |
|---|---|---|---|---|
| Min Dong Wikipedia, half of the characters, first scoring | 91.9% | **96.9%** | **91.4%** | 4.6% |
| Chinese Wikipedia, half of the characters, first scoring | 90.9% | **97.4%** | **96.1%** | 0.2% |
| Min Dong Wikipedia, all, as shipped (development figure) | 92.8% | 97.2% | 93.6% | 3.4% |
| Chinese Wikipedia, all, as shipped (development figure) | 92.2% | 97.9% | 97.0% | 0.3% |

The halves are by character (sha256 of the character, odd). The first two rows were scored once, with rules made on the other half, and belong to the tables before the last changes. **No half is unseen any more**: after that scoring
its errors were looked at and it was scored again several times. Then the inferred readings were taken out (a decision on the development half) and traditional
characters that one simplified character stands for got rows of their own (隻 `ciáh`, not 只 `cī`); the last two rows are development figures. The program and the script that scored give the same phonemes for all 1,921 pieces of text of the Min Dong Wikipedia.

## Known gaps

* Native words whose character no list has are left out: 敆 𡅏 倛 囝 𣍐 嚽 価, and the names of chemical elements. They are 3% of the articles.
* Characters of standard Chinese without a reading: 哪 沿 (the only ones among the 1,000 most frequent), 您 综 啦. They are named and not replaced by a word of the dialect.
* About 8% of the characters of known words differ from the reading of the word in Wiktionary, often because the other of two readings was taken (同 `dè̤ng` for `dùng`).
* Assimilation and the close rime are common, not obligatory, in speech; they are always applied. Words of four syllables follow the fast pattern (low first syllables).
* The use of siŏh and lâng before the units of large numbers follows single entries, not a description of the numerals.
* 2026-12-23: 维基百科 福州话 (https://zh.wikipedia.org/zh-cn/福州话) agrees with the assimilation, the close rimes and the sandhi of two syllables (福州 huʔ˨˩, 中国 tyŋ˥˧ as here). Its one example of three
  syllables, 独立日 tuʔ˨˩ liʔ˧ niʔ˥, has a low first syllable where this file has ˧; one example, not changed.
