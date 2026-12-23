# Navajo (`nv`)

Diné bizaad in the standard alphabet. Tones are Chao letters at the end of the syllable: high ˥, low ˩, falling ˥˩ (áa), rising ˩˥ (aá). b d g dz j dl are the unaspirated p t k t͡s t͡ʃ t͡ɬ. A vowel at the start of a word gets its glottal stop, n before a consonant is a syllable.

Notation (`tools/collapse_nv.py`): the gold writes tones as accents on the vowels, ours stand after the syllable; the function converts one to the other (nothing is dropped, tones are scored). hw is written hw / hʷ / xʷ, dl as tl / tɬ. The raw column counts every tone mark as an error and says nothing.

Numbers to 999,999,999 after languagesandnumbers.com, checked against the Wiktionary number module and Wikipedia "Navajo
grammar", section Numerals. No word for the decimal mark or for % was found.

Letter values: Spanish Wikipedia, "Idioma navajo" (letter table with IPA), and Wikipedia, "Navajo phonology"; checked against the dev part of
nav_latn_broad. Both write x for h at the start of a word, the word list h; h is kept.
No espeak voice.

## Scores

Gold: nav_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 790 | polyg2p | 2.3% / 82.8% | 91.1% / 1.9% |
| test | 199 | polyg2p | 4.5% / 83.5% | 90.5% / 2.0% |
