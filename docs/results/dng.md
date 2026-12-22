# Dungan (`dng`)

Rule file `data/rules/dng.rules`, Cyrillic orthography. The letters have one value each; җ ч are palatal before и е ё ю я ү, у is ou, but u after б п м
ф в, н closes a syllable when no vowel follows (ан æ̃, ын əŋ, он ɑŋ), ы is a syllabic z̩ or ʐ̩ after sibilants, a final р is ɻ. Numbers to 100 million.

Sources: Wikipedia "Dungan language"; Wiktionary for the values of the finals and for number words.

**Score.** Development part of the Wiktionary list, 217 words: 84.8% of words, 3.3% phone errors, with the folds of `tools/collapse_dng.py` (the tones, which are not
written, and the length mark of ё). That list is made by a rule program of Wiktionary. More than half of the errors are the list's
older reading vou mou for ву му: the program now reads у as u after б п м ф в, and so does this file. Most others are the final р.

## Known gaps

* No tones: the orthography does not write them. No running text was at hand for a check.
* Russian and Arabic loans with letters outside the native syllables are read letter by letter; р before a vowel is ɻ (the list has l).

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **90.4%** of 52 words, 2.2% phone errors (without the folds of `tools/collapse_dng.py`: 0.0%).
