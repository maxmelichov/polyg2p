# Lule Sámi (`smj`)

Rule file `data/rules/smj.rules`. b d g are voiceless [p t k], voiced only in the third quantity (bb dd gg, bm dn dnj gŋ);
p t k are aspirated at the start of a word. A cluster with a doubled last consonant (gålmmå, vihtta) is third quantity and its
first consonant is long: [kɔlːmɔ, vihːta]. ä = [ea], stressed e = [eː], å = [ɔ]. Stress on the first syllable, secondary on
later odd ones.
Sources: Wikipedia "Lule Sámi" and "Pite Sámi", Wiktionary number list, Chan, Numeral Systems.

**Score.** Reference: [NorthEuraLex](https://github.com/lexibank/northeuralex) (Dellert et al. 2020, CC BY 4.0). Its IPA was made from the
spelling by the authors' own rules, so this is agreement with another reading of the grammars, not with a speaker. Words with sha256 % 5 = 0
were kept apart and scored once (2026-12-22): **100.0%** of 235 words, 0.0% phone errors (without the folds of `tools/collapse_smj.py`:
1.3%). On the other 948 (development part): 99.9%. The two differ in how they write quantity, voicing, a and á, so these
are folded and not tested: the number says that the letters and digraphs are read alike, not that the lengths are right.

Known gaps: second against third quantity of plain doubled consonants (ll, mm, ss) is not in the spelling. To check by a speaker:
final -e ([e] here, [ie] in some descriptions), the words for 1000 (`duhát`) and million (`millijåvnnå`).
