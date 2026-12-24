# Gan (`gan`), Xiang (`hsn`) and Jin (`cjy`) in Chinese characters

Each is read in the speech of one city: Nanchang (`gan`), Changsha (`hsn`), Taiyuan (`cjy`). Simplified and traditional characters are both read.
`src/sinitic.rs` takes words, numbers and the choice between the readings of a character (长 *cháng*, *zhǎng*) from the Mandarin engine and turns
each character with its Mandarin reading into the reading of the city, with `data/sinitic.tsv` (`tools/build_sinitic.py`). `zh.lex` is needed.

Text written in standard Chinese gets the words of standard Chinese in the pronunciation of the city; words are not translated. Common characters of
written Gan and Xiang (嗰 佢 渠 冇 咯 哩 么子) are read. The function words, too, are the Mandarin words in the sounds of the city (不 is not turned into the
negation of the city), with one exception: 这 in Nanchang and Changsha has the word said for it, ko.

## Sources

* 北京大学《汉语方音字汇》 (1962), the characters of the three cities with the corrections named below, as digitised in lexibank/beidazihui (CC BY 4.0): 2,686 rows with the function words, 96% of the characters of running text.
* The rest, 4,273 rows, follows from the regular correspondence: the Middle Chinese class of the character (廣韻, nk2028/tshet-uinh-data, CC0) and its Mandarin
  reading, compared with the characters of the book that share them. A character outside both gets the most regular reading of its Mandarin syllable.
* Pronouns and particles of Nanchang and Changsha: 《汉语方言词汇》 (1964) in lexibank/beidasinitic (CC BY 4.0). It does not have Taiyuan, whose pronouns and particles
  follow the regular correspondence.
* 维基百科 南昌话, 赣语, 长沙话, 太原话: tone values, tone sandhi, the light entering tone and the rule of aspiration in Nanchang.

## Notation

`onset glide vowel coda tone`; `tɕ tɕʰ ɕ ɲ`, `ʈʂ ʈʂʰ ʂ ʐ` (Changsha), aspiration `ʰ`, nasal vowels `iẽ yẽ õ ə̃` (Changsha), `æ̃ ɒ̃` (Taiyuan), the vowel of 子 `ɹ̩`, of 是 in Changsha `ɻ̩`; final stops `t k` in Nanchang, `ʔ` in Taiyuan.
A neutral syllable has no tone letter. `ŋ` before a vowel in Taiyuan (我) is `ɣ` in later descriptions; the scoring below takes them as one.

| | dark level | light level | rising | dark departing | light departing | entering | light entering |
|---|---|---|---|---|---|---|---|
| Nanchang | ˦˨ | ˨˦ | ˨˩˧ | ˦˥ | ˨˩ | ˥ | ˨˩ |
| Changsha | ˧ | ˩˧ | ˦˩ | ˥ | ˨˩ | ˨˦ | |
| Taiyuan | ˩ | (the same) | ˥˧ | ˦˥ | (the same) | ˨ | ˥˦ |

* Nanchang: a light level syllable has ˨˦ after an aspirated onset (铜) and ˦˥ after a plain one (农); a dark departing one is ˨˩˧ after an aspirated onset (菜). The book of
  1962 has one entering tone; characters with a voiced stop or fricative in Middle Chinese (毒, 十; 65 characters) get the light one of
  the later descriptions. 23 such characters (白 实 或 术 族 习) keep the dark one of the book, because the references have it too.
  Before another syllable of the word ˨˩˧ is ˩˧, ˨˦ or ˨˩.
* Taiyuan: the sandhi of two-syllable words (表演 ˩˥˧, 星星 ˩˧˥, 学习 ˧˥˥˦), applied to every pair in a word.
* The voiced stops of Middle Chinese are aspirated in Nanchang (直 `tsʰət`, 朋 `pʰuŋ`) and plain in Changsha in the light level tone (才 `tsai`, 唐 `tan`). Where the digitised
  book has it otherwise (19 and 17 characters) the rule replaces the value of the book; 跌 笨 杂 炸 keep it.
* Changsha: n and l are one sound, written `l`.

## Accuracy (2026-12-23)

Share of the characters whose reading (onset, rime and tone) is one the reference gives for that character. References, used for checking only: Wiktionary
(1,650 to 1,900 characters per city) and the tables 南昌, 長沙 and 太原 of 漢字音典 (3,150 to 3,700 characters, from 《南昌方言同音字汇》, 《长沙方言研究》, 《太原话音档》).
Texts: twelve articles of the Chinese Wikipedia (89,000 characters) and the Universal Declaration of Human Rights in the language itself (2,500). Characters without an entry in
the reference (about 20% for Wiktionary, 1 to 5% for 漢字音典) and neutral syllables are left out; the latter are 3% of the articles and 8% of the Declaration in Changsha
(的 们 子), under 1% elsewhere.

| running text | reference | Nanchang | Changsha | Taiyuan |
|---|---|---|---|---|
| articles, unseen half, without the lists | Wiktionary | **87.9%** | **91.1%** | **92.5%** |
| | 漢字音典 | **93.3%** | **95.0%** | **94.5%** |
| Declaration, unseen half, without the lists | Wiktionary | **93.3%** | **82.8%** | **85.7%** |
| | 漢字音典 | **95.9%** | **85.2%** | **88.5%** |
| articles, all characters, as shipped (development figure) | Wiktionary | 93.1% | 93.5% | 94.0% |
| | 漢字音典 | 96.0% | 97.5% | 96.4% |
| Declaration, all characters, as shipped (development figure) | Wiktionary | 95.3% | 92.8% | 93.7% |
| | 漢字音典 | 96.8% | 96.1% | 96.1% |

How clean the split is: the first rules were written on half of the characters (sha256 of the character, even) and the other half, the unseen one, was scored afterwards.
It has been scored more than once since, and the lists of slips of the digital book and some corrections of whole classes (the rimes of 定 and 文, the aspiration in
Nanchang and Changsha) were made after looking at characters of both halves. The lists of the script (`SLIPS`, `OTHER`, `KEPT`; about 150 characters) were chosen because
the book differs from both references, or agrees with them against a rule. The values come from the sound correspondences or from the book and not from the references, but
the choice favours the score. So the first four rows, without the lists, are the nearest to an independent figure; the last four are development figures and too high.

The three ways a character gets its reading (漢字音典; the articles, as shipped: development figures). Only the first is a source; the other two are inferred, the third is a guess:

| | share of the text | Nanchang | Changsha | Taiyuan |
|---|---|---|---|---|
| book of 1962 with the corrections, and function words | 96.0% | 96.4% | 98.2% | 96.9% |
| derived from the Middle Chinese class | 3.9% | 79.4% | 72.1% | 75.9% |
| guess from the Mandarin syllable (99, 146 and 98 characters, each once) | 0.07% | 43% | 36% | 61% |

By character (unseen half, each once) those of the book are right in 93.0%, 92.8%, 94.7% and those derived in 71.8%, 67.0%, 74.3%. The two references agree with each other on
94 to 97% of the characters. A reading that exists but is wrong in its sentence counts as right, so the true figure is a little lower. Tone sandhi is not measured: the
references give characters alone. The rule of the light entering tone in Nanchang holds for 43 of the 64
voiced characters that 漢字音典 has; for derived characters, which have no value of the book to keep, it is probably no better.

## Known gaps

* The speech is that of the 1950s: Changsha keeps `ʈʂ` apart from `ts` and `si` from `ɕi`, which younger speakers do not, and has `oŋ` where they have `ən`.
* Of a literary and a colloquial reading the literary one is taken: 白 `pɛt` and not `pʰak` in Nanchang, 在 with ˥ and not ˨˩ in Changsha.
* About 110 of the book's characters differ from both references and are kept, because the correspondence gives nothing clearer or the book is consistent (杯 `pəi` in
  Nanchang, later `pi`).
* The final particles 呢 吧 吗 have no source; they have the regular reading without a tone, 呢 in Nanchang `lɛ` without the stop of the regular `lɛt`. 们 `mən` and 哪 `la` of
  Nanchang are regular too: the vocabulary has other words there (tuŋ, lai). 婿 in Changsha has ˩˧ as in the book, ˨˦ in both references. 咖 and 哒 of written Xiang are read by their Mandarin syllable.
* Taiyuan: 子 们 着 这 怎 have the regular reading and not the special weak forms of the city (子 with a glottal stop).
* Neutral tone only on particles, 们 and 子. Tone sandhi of Taiyuan between words (also 箱箱, 八筒, which the Mandarin lexicon takes for two), and of two departing tones (唱戏), where the sources differ, is not modelled.
* The city stands for the whole group: other Gan, Xiang (Shuangfeng, Loudi) and Jin speech differs much.
