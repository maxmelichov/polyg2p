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

## 2026-12-22: Wiktionary IPA with stress marks

The WikiPron files drop the stress marks, so stress was unmeasured until now. This set is the IPA of the Mongolian entries of en.wiktionary
(kaikki.org dump, CC BY-SA, evaluation only, not in the repository), split by sha256(word) % 5: bucket 0 is test, scored once on this date,
the rest is dev, which the rules were tuned on. Words: through `tools/collapse_mn.py`. Stress: position of the stressed vowel, words of two
or more syllables whose entry marks it. Where this section and the text above disagree, this section is the current state.

| set | system | words right | stress right |
|---|---|---|---|
| dev (3,041 words, stress on 2,168) | before | 88.1% | 45.6% |
| dev (3,041 words, stress on 2,168) | after | 92.3% | 33.4% |
| test (746 words, stress on 532) | before | 88.9% | 44.5% |
| test (746 words, stress on 532) | after | 92.9% | 31.2% |

The gold mixes two transcriptions: hand-written Ulaanbaatar entries (reduced ə after the first syllable, final short vowels silent) and the
output of a Wiktionary template that spells every vowel. The engine now follows the first. `collapse_mn.py` scores what both share (the
consonants and the first vowel with its length); `POLYG2P_MN_STRICT=1` keeps every vowel, for the hand-written entries only: 72.3% before,
90.4% after on 394 dev entries, and stress 92.9% to 99.2% on the 241 of them that mark it.

**The stress column goes down, and the two conventions disagree about why.** The hand-written entries stress a later long vowel (73 of the
78 words that have one; the new rule is right on all 78, the old one on 68). The other entries mark the first syllable in about 90% of the
words, long vowel or not. The engine follows the hand-written ones; a reader who trusts the others should take the first syllable instead.
WikiPron with the new collapse: 95.0% / 89.5% (frequent words / all) before, 95.8% / 93.2% after. There is no espeak voice.

## Ordinals and square units (2026-12-23)

`18-р` is an ordinal (арван наймдугаар; -дүгээр after a word of front vowels), as is a Roman numeral before зуун: Unicode CLDR (`common/main/mn.xml`) writes the same month
as `1-р сар` and нэгдүгээр сар. `км²` is квадрат километр (same file; километр квадрат is also said). `14 өөр` has the numeral before a noun (арван дөрвөн).
