# Lü (`khb`)

Rule file `data/rules/khb.rules`, New Tai Lue script: vowel signs before the consonant are put in place, high and low consonants with the two marks give the six
tones, t͡s and s are palatal before i e ɛ, vowels are long in open syllables. Numbers with the Lü words, ᦌᦱᧁ for 20 and ᦵᦀᧆ for a final one.

Sources: Wikipedia "New Tai Lue alphabet", "Tai Lue language"; Wiktionary for number words.

**Score.** Development part of the Wiktionary list, 414 words, tones included, no folds: 97.6% of words, 0.9% phone errors. That list is mostly made by a rule
program of Wiktionary from the same spelling, so the score says that the rules agree with it, not more.

## Known gaps

* No running text in this script was at hand for a check. The Tai Tham spelling of the language is not read.
* First syllables of Pali words (vi-, su-, tha-) get a tone and a long vowel. The order of the parts above 100 follows Lao and Thai.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **96.5%** of 115 words, 0.8% phone errors.
