# Mongolian, Khalkha (`mn`, also `mon`, `khk`)

Rules only (`src/mn.rs`), Cyrillic script, no lexicon. espeak-ng has no Mongolian voice, so there is no
baseline and no notation to copy: standard IPA as in the broad Wiktionary transcription. The obstruent
contrast is aspiration (`б д г` -> `p t ɡ`, `п т к` -> `pʰ tʰ kʰ`, `ж` `tɕ`, `ч` `tɕʰ`, `з` `ts`, `ц` `tsʰ`),
`л` is the lateral fricative `ɮ`, a final or pre-velar `н` is `ŋ`, doubled vowels and `ий ай` are long
(`аа aː`, `ай æː`), `ь` palatalises, `е ё ю я` are `j` + vowel. Stress: the first syllable, or the first
long-vowel syllable when the first is short and a later one is long.

## Accuracy vs Wiktionary (WikiPron `mon_cyrl_broad.tsv`): weak evidence

`tools/eval_acc.py mn --no-espeak --words` on the 3 270 all-Cyrillic-letter headwords, with
`tools/collapse_mn.py` (folds vowel quality pairs, aspiration, palatalisation, ɢ/ɡ/k, ɮ/l, r variants
and the reduced vowel ə, which the gold writes where it does not drop a vowel; keeps length).

| set | polyg2p word acc | PER |
|---|---|---|
| all-Cyrillic-letter gold headwords (3 270, uniform) | 70.2% | 6.0% |

The gold is a broad transcription from several contributors and is inconsistent about short vowels in
non-initial syllables (written `ə`, written in full, or dropped: `ажил` -> `aʧl`), loan words and
reduced vowels. Reducing all such vowels to `ə` was tried and **lowered** the score (70% -> 47%), because
the gold keeps many full vowels, so it is not applied. Treat the number as indicative; stress and the
vowel harmony allophones are unmeasured. There is no espeak voice to compare with.

## Known gaps

* Short-vowel reduction/deletion in non-initial syllables, epenthetic vowels in clusters.
* Vowel-harmony allophones (`а` front/back), the aspiration of word-final stops, Russian loan phonology.
