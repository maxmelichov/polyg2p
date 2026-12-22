# Kali'na (Carib) (`car`)

Suriname spelling of Courtz. Grave accent = h or glottal stop after the vowel; palatal consonants after i; second open syllables long; final n a nasal vowel; a weak first i is dropped.

Notation (`tools/collapse_car.py`): the gold is narrow with several village variants for a word: optional voicing of p t k between vowels, w, r, the palatal t. Where a word has ʔ or a long consonant for the long vowel, the spelling does not show it.

Numbers: published up to 400 (twenties); 800 to 159,999 built the same way (ours). No word for zero.

After the test score one bug seen on dev was fixed (no long vowel before a glottal stop: wòi); the test was not run again.

Sources: Wikipedia (Kalina language), languagesandnumbers.com. Further reading (not consulted): Courtz, A Carib Grammar and Dictionary (2008).

## Scores

Gold: car_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 191 | polyg2p | 46.1% / 13.4% | 85.9% / 4.1% |
| test | 41 | polyg2p | 58.5% / 10.9% | 82.9% / 3.6% |
