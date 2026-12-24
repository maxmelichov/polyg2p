# Classical Syriac (`syc`)

Rule file `data/rules/syc.rules`: pointed text in East or West Syriac vowels, the traditional eastern values (ā `ɑ` apart from
ō `o`): Wikipedia "Syriac alphabet". The t behind a silent n is hard and long (ܡܕ݂ܝܼܢ݇ܬܵܐ). Unpointed words come out as consonants. When the dots of `b g d k p t` are missing they are
read as soft after a vowel and hard when long. Added: long consonants after short vowels, schwa in clusters, stress on a closed
last syllable, else on the one before. Numbers to 999,999.

**Status: indicative.** WikiPron keys its 8,000 Syriac rows by unpointed page titles; only 50 entries of the kaikki.org extract
have a pointed headword (`tools/kaikki_gold.py`), too few to measure anything well.

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 38 | 47.4% / 16.1% | 60.5% / 12.2% |
| test (one look) | 12 | 58.3% / 16.4% | 66.7% / 12.5% |

The fold (`tools/collapse_syc.py`) drops vowel length and the optional schwa of the gold. espeak-ng has no voice.
Known gaps: soft `t` of the feminine ending after a consonant (`kanθɑ`), Greek loans with `p`.

Numbers: the Wiktionary entries and the Wiktionary translations, Classical Syriac and Aramaic in Syriac script (ܚܕܥܣܪ 11, ܐܪܒܥܣܪ 14, ܥܣܪܝܢ
20, ܡܐܐ 100, ܡܐܬܝܢ 200); the vowel signs are ours.

There is no word for 0 in the sources: 0 is read in Arabic (our choice).
