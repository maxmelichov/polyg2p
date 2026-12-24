# Kali'na (Carib) (`car`)

Suriname spelling of Courtz. Grave accent = h or glottal stop after the vowel; palatal consonants after i; second open syllables long; final n a nasal vowel; a weak first i is dropped.

Notation (`tools/collapse_car.py`): the gold is narrow with several village variants for a word: optional voicing of p t k between vowels, w, r, the palatal t. Where a word has ʔ or a long consonant for the long vowel, the spelling does not show it.

Numbers: by twenties, 200 and 300 with words of their own (`ajɲapaːtoɽo kaɽiʔɲa` 200), published up to 380; from 400 (twenty twenties) on built the same way (ours).
The source says that loan words replace the higher numbers. No word for zero.

After the test score one bug seen on dev was fixed (no long vowel before a glottal stop: wòi); the test was not run again.

Sources: Wikipedia (Kalina language); H. Courtz, "A Carib grammar and dictionary" (2008), 2.13.1 (numbers).

## Scores

Gold: car_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 191 | polyg2p | 46.1% / 13.4% | 85.9% / 4.1% |
| test | 41 | polyg2p | 58.5% / 10.9% | 82.9% / 3.6% |

No word for zero was found: the Dutch one is read, which is our choice.
