# Mohawk (`moh`)

Kanien'kéha in the 1993 standard spelling. en, on are ʌ̃, ũ; t k kw ts are voiced before a voiced sound; i or y before a vowel is j; th, sh are two sounds. The acute accent gives the stress, the grave with a colon the falling tone, written ˥˩ after the syllable (onekwèn:ta oneɡʷˈʌ̃ː˥˩da).

Notation (`tools/collapse_moh.py`): tones (marked in one gold entry), the glottal stop before a first vowel and at the end of a word, r / l by community.

Numbers: standard forms to 9,999 (oié:ri tewen'niáwe 1000); 1 to 200 also in Chan's "Numeral Systems of the World's
Languages" (Numeralbank copy, N. Bonvillain), whose 1000 is énska thówsen: a speaker should say which one is in use.
From 10,000 on the digits are read.

Sources: Wikipedia (Mohawk language), languagesandnumbers.com. The test set is 6 words: indicative only.

## Scores

Gold: moh_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 23 | polyg2p | 30.4% / 20.3% | 95.7% / 0.6% |
| test | 6 | polyg2p | 0.0% / 35.4% | 83.3% / 4.3% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
