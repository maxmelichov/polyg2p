# Navajo (`nv`)

Diné bizaad in the standard alphabet. Tones are Chao letters at the end of the syllable: high ˥, low ˩, falling ˥˩ (áa), rising ˩˥ (aá). b d g dz j dl are the unaspirated p t k t͡s t͡ʃ t͡ɬ. A vowel at the start of a word gets its glottal stop, n before a consonant is a syllable.

Notation (`tools/collapse_nv.py`): the gold writes tones as accents on the vowels, ours stand after the syllable; the function converts one to the other (nothing is dropped, tones are scored). hw is written hw / hʷ / xʷ, dl as tl / tɬ. The raw column counts every tone mark as an error and says nothing.

Numbers to 999,999,999 after languagesandnumbers.com. No word for the decimal mark or for % was found.

Letter values written from general knowledge, no source opened; checked against the dev part of nav_latn_broad. Further reading (not
consulted): McDonough, The Navajo Sound System (2003); Young & Morgan, The Navajo Language (1987). No espeak voice.

## Scores

Gold: nav_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 790 | polyg2p | 2.3% / 82.8% | 91.1% / 1.9% |
| test | 199 | polyg2p | 4.5% / 83.5% | 90.5% / 2.0% |
