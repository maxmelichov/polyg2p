# Yoruba (`yo`)

Rule file `data/rules/yo.rules`: standard Yoruba (Nigeria) from the tone-marked orthography. Tones are written as letters
after the vowel, `˥ ˧ ˩` for high, mid and low; no stress. Nasal vowels come from a syllable-final `n` and from the
nasal before the vowel (`mu` `mũ`, `na` `nã`); a syllabic nasal takes the place of the next consonant (`m̩ n̩ ŋ̩`).

Text typed without tone marks or dots below is read as it stands (mid tones, plain `e o s`), with one exception: a final `en on` is `ɛ̃ ɔ̃`
(`awon` `a˧wɔ̃˧`), since `e o` have no nasal counterpart (Wikipedia "Yoruba language"). `c`, which only names and loans have, is `k`, and `s`
before `e i y`; `ch` stays `t͡ʃ`.

Numbers: 0 to 100 from the Wiktionary number module and UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy)
(àrúndínlọ́gbọ̀n 25, àádọ́rùn-ún 90); above 1000 the decimal count of the FLORES-200 sentences (ẹgbẹ̀rún mẹ́ta 3000, mílíọ̀nù mẹ́wàá), not
the traditional one (ẹgbàá 2000, ọ̀kẹ́ 20,000).

## Accuracy

Gold: the English Wiktionary's Yoruba entries (kaikki.org extract, CC BY-SA, evaluation only), tone-marked headword
against IPA, 4,724 rows, `yo_gold.tsv` in the gold folder:
`uv run tools/kaikki_gold.py kaikki.org-dictionary-Yoruba.jsonl yo_gold.tsv --all --drop 'ị|ụ|gh|gw'` (the extract of 2026-12-22 gives
4,767 rows and the same dev score). The WikiPron file has the same transcriptions but its headwords carry no tone marks, so tone cannot
be scored on it. Entries with the dialect letters `ị ụ gh gw` (Ekiti and others) are left out. Split by `sha256(word) % 5`.
`lang` also folds the place of the syllabic nasal (the gold writes `ŋ` everywhere).

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 3,642 words | 90.5% / 95.7% | 1.6% / 0.8% |
| test, 897 words, scored once 2026-12-22 | 92.1% / 96.4% | 1.3% / 0.7% |

Tones count in every row. espeak-ng has no Yoruba voice.

## Known gaps

* The gold contracts some low-high vowel pairs (`mélòó` `mé.ꜜló`, `kẹ́kọ̀ọ́`), about 40% of them; the file keeps both vowels.
* Loans keep an oral vowel after `n m` in the gold (`Sùdáànì`); the rule nasalises it.
* The pronoun and progressive marker `ń` takes its place from the next word (`ń bọ̀`); across words it stays `n̩`.
* Numbers use the traditional count (25 = 30 - 5) with the forms of the Wiktionary number entries; above 200 the added part
  follows `ó lé`. Not checked by a native speaker.
