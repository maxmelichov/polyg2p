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

* Most words are not read as words. The script marks syllables, not words, and the engine splits at the tsheg. Since 2026-12-22 two
  syllables that stand alone, and a syllable with a nominal ending (པ པོ བ བོ མོ), are read as one word: only the first syllable keeps a low
  tone, the falling tones are left to the last one, and a low stop inside has no aspiration. That brought the development part from 43.6%
  to 54.3% (lang; PER in the table is from before). The test part was not scored again, so its 35.4% is the older file.
  Longer words in running text would need word segmentation, and there is no vowel harmony.
* 114 of the 456 development words still wrong differ only in the tone of the last syllable, which the reference leaves out there.
* The order of the number words from 10 000 on and the words for the decimal point, the minus sign and the symbols come
  from no source that was opened; a native speaker should check them.
