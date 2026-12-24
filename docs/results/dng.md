# Dungan (`dng`)

Rule file `data/rules/dng.rules`, Cyrillic orthography. The letters have one value each; җ ч are palatal before и е ё ю я ү, у is ou, but u after б п м
ф в, н closes a syllable when no vowel follows (ан æ̃, ын əŋ, он ɑŋ), ы is a syllabic z̩ or ʐ̩ after sibilants, a final р is ɻ. Numbers to 100 million.

Sources: Wikipedia "Dungan language", Russian Wikipedia "Дунганский язык" (three tones in the standard, not written; у əu and ʊ); Wiktionary for the values of the finals and for number words.

**Score.** Development part of the Wiktionary list, 217 words: 81.1% of words, 4.0% phone errors, with the folds of `tools/collapse_dng.py` (the tones, which are not
written, and the length mark of ё). That list is made by a rule program of Wiktionary. More than half of the errors are the list's
older reading vou mou for ву му: the program now reads у as u after б п м ф в, and so does this file. и after ф в г к х is read ɪi after Russian Wikipedia (Salmi 2007,
Lin Tao 2012), the list has i: 84.8% before that change. Most others are the final р.

## Known gaps

* No tones: running text does not write them. Dictionaries mark the second with ъ and the third with ь after the syllable; these two are read (маъ ma˥˩, маь ma˦). No running text was at hand for a check.
* Russian and Arabic loans with letters outside the native syllables are read letter by letter; р before a vowel is r (Russian Wikipedia; in speech also l, as in the list).

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **90.4%** of 52 words, 2.2% phone errors (without the folds of `tools/collapse_dng.py`: 0.0%).
