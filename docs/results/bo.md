# Tibetan (`bo`)

Rule file `data/rules/bo.rules`: the Lhasa standard, read syllable by syllable from the classical spelling (root letter,
silent prefixes and superscripts, the vowel that is not written, umlaut before d n l s, two registers with a level and a
falling tone). Status: indicative.

## Accuracy

Gold: the Lhasa entries of WikiPron `bod_tibt_broad.tsv`, 1 258 words. The file also has old forms (marked `*`) and other
dialects; an entry counts as Lhasa when it has no `*` and every tone in it is ˥˥, ˩˨, ˥˨ or ˩˧˨. The filter looks at the
notation only, before the split.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev, all | 998 | 32.6% / 23.9% | 43.6% / 19.1% |
| test, all | 260 | 28.5% / 26.6% | 35.4% / 21.2% |
| dev, one syllable | 353 | 65.4% / 9.7% | 81.3% / 5.3% |
| test, one syllable | 81 | 67.9% / 9.9% | 80.2% / 6.8% |

`broad` folds only notation marks, `lang` also `tools/collapse_bo.py`. espeak-ng has no voice for the language. The test split was scored once.
The one-syllable rows are part of the rows above.

## Known gaps

* The script marks syllables, not words. Two syllables between case particles, shads or spaces are read as one word and four as two
  (2026-12-23); longer words would need word segmentation, and there is no vowel harmony.
* 57 of 70 aspirates at the head of a second syllable are kept in the list and lost here, after the textbook (below).
* e o ø before a syllable with i u y are heard as i u y (ཚེ་རིང tsʰiriŋ). The textbook calls it a habit below the level of the spelling, the list
  writes it in 8 of 25 words: not done. The rising tone of a long second syllable after a low one is not written either.
* The order of the number words from 10 000 on and the words for the decimal point, the minus sign and the symbols come
  from no source that was opened; a native speaker should check them.

## 2026-12-23: words of two syllables

The rules had been read off the word list; they are now those of a textbook with a Tibetan co-author (Sung and Lha Byams Rgyal, lesson 4, see the
head of the rule file): level tone on the first syllable, high or falling on the second, no aspiration in the second (ཆུ་ཚོད tɕʰu˥˥tsøː˥˨). A Chinese
summary says the same of phrases: 前无降调，后无低调, "no falling tone before, no low tone after" (blog.sina.com.cn/s/blog_4160338f010007t5.html).

| Lhasa entries, development part (997) | word acc lang | PER lang |
|---|---|---|
| before | 54.4% | 14.3% |
| four syllables as two words | 54.9% | 13.8% |
| and no aspiration in the second syllable | 50.5% | 14.6% |

With the tones left out of the comparison it is 71.9%, before 76.8%. The last step goes against the word list, which keeps the aspirate in 89 words and drops it in 32. All three descriptions drop it; the textbook calls
the aspirated reading understood but "unnatural and unauthentic to native ears". In running text the rule also reaches any two syllables that the file takes for one word.
Numbers are read as words, with the consonants heard between the syllables: 11 tɕuʔtɕiʔ, 14 tɕupɕi, 15 tɕø̃ŋa, 40 ɕiptɕu.

## 2026-12-23: nasals between syllables, short i e, tone of the second syllable

* Silent མ འ ལ before a stop are heard as a nasal at the end of the syllable before it, when that one ends in a vowel or in a silent ད ས ལ: དགའ་ལྡན kantɛ̃, བོད་ལྗོངས
  pʰø̃tɕoŋ, ཨ་མདོ ʔamto, ས་འགུལ saŋkyː ("leftward liaison", Sung and Lha Byams Rgyal, 4.3.3). མ is m before t and ts, as the list has it. Not after ག, and not
  འ before an aspirate (གཟའ་འཁོར), where the list has none.
* A lost ད or ས leaves i and e short (སྐྱིད ci˥˨): the falling and rising-falling tones are short (4.1.1 there).
* The genitive འི ends a word in running text (རྒྱ་མཚོའི་ངོས).
* Scoring: the list writes no tone on 106 of 250 level second syllables and ˥˥ on the others, with the same endings and nouns on both sides (པ 15 and 24 times).
  Its guide calls the unmarked ones neutral; the textbook keeps a neutral tone for particles and gives nouns a high one. `tools/collapse_bo.py` now takes ˥˥ after the first
  syllable and no tone for the same. A low or falling tone there still counts.

| Lhasa entries, development part | seen (656) | unseen (342) | PER, all |
|---|---|---|---|
| before | 51.5% | 48.5% | 14.7% |
| the same rules, tone fold | 61.7% | 59.1% | 10.3% |
| new rules, tone fold | 64.0% | 62.6% | 9.7% |
| tones left out, before | 72.1% | 71.6% | 8.2% |
| tones left out, new rules | 75.2% | 75.1% | 7.4% |

The unseen third was looked at only as a number. With the aspirates of the second syllable kept the new rules would have 69.7% and 64.6%.
