# Lule Sámi (`smj`)

Rule file `data/rules/smj.rules`. b d g are voiceless [p t k], voiced only in the third quantity (bb dd gg, bm dn dnj gŋ);
p t k are aspirated at the start of a word. A cluster with a doubled last consonant (gålmmå, vihtta) is third quantity and its
first consonant is long: [kɔlːmɔ, vihːta]. ä = [ea], stressed e = [eː], e and o of later syllables = [ie uo], å = [ɔ]. Stress on the first syllable, secondary on
later odd ones.
Sources: Norwegian (nynorsk) Wikipedia "Uttale av lulesamisk skriftspråk"; sound and number tables of Giellatekno, Tromsø; Wikipedia "Lule Sámi" and "Pite Sámi", Wiktionary number list, Chan, Numeral Systems.

**Score.** Reference: [NorthEuraLex](https://github.com/lexibank/northeuralex) (Dellert et al. 2020, CC BY 4.0). Its IPA was made from the
spelling by the authors' own rules, so this is agreement with another reading of the grammars, not with a speaker. Words with sha256 % 5 = 0
were kept apart and scored once (2026-12-22): **100.0%** of 235 words, 0.0% phone errors (without the folds of `tools/collapse_smj.py`:
1.3%). On the other 948 (development part): 99.9% then, **67.7%** (5.1% phone errors)
with the rules of today (2026-12-23), which read e and o after the first syllable as [ie] and [uo], after the two sources above. The reference writes [uo] for this o too, but [e] for this e: 304 of the 306 words that differ
differ in nothing else, and with that folded 99.8% agree. It is not folded, because [ie] and [e] are two sounds. The test figure was measured with the earlier rules. The two differ in how they write quantity, voicing, a and á, and it spells the diphthong oa letter by letter,
[uɔɑ] for our [oɑ]; these are folded and not tested (oa makes 3.1 points: without it 64.6%): the number says that the letters and digraphs are read alike, not that the lengths or the first part of oa are right.

Known gaps: the pages opened speak of the first syllable of the word and say nothing on compounds, so e and o in the first syllable of a second member are read [ie uo] like
any later one (no development word has one there). Second against third quantity of plain doubled consonants (ll, mm, ss) is not in the spelling. 1000 is `tuvsán`, the word of the norm; `duhát` is also used
(Giellatekno). From Giellatekno's
repository `giellalt/lang-smj` (GPL 3) only letter values were read, nothing was copied.
