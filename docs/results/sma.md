# South Sámi (`sma`)

Rule file `data/rules/sma.rules`. Variety: northern dialect values, spelling of 1978 (æ/ä and ø/ö both read). b d g are
voiceless, p t k aspirated at the start of a word, o = [u], u = [ʉ], å = [o], ae = [aː], ï = [ɨ], öö/øø = [øː], infinitive -dh = [t].
Stress on the first syllable, secondary on the last but one in longer words.
Sources: Wikipedia "Southern Sámi", Ylikoski 2017 for -dh (read only as a search extract), Wiktionary number list, Chan.

**Score.** Reference: [NorthEuraLex](https://github.com/lexibank/northeuralex) (Dellert et al. 2020, CC BY 4.0). Its IPA was made from the
spelling by the authors' own rules, so this is agreement with another reading of the grammars, not with a speaker. Words with sha256 % 5 = 0
were kept apart and scored once (2026-12-22): **94.2%** of 208 words, 1.2% phone errors (without the folds of `tools/collapse_sma.py`:
0.5%). On the other 837 (development part): 93.5% (91.6% before). Corrected from it, with the vowel table of Wikipedia: öö
and øø are [øː] (was [oe]). Folded and therefore not tested: the voicing of b d g and the infinitive ending -dh, which the reference spells
out as [dh].

Known gaps: i for [ɨ] is read [i] where the text does not write ï; -dh is [jh] in the southernmost dialects.
To check by a speaker: the words for 1000 and million.
