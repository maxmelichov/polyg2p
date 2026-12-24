# Plains Cree (`crk`)

y dialect, in SRO (circumflex or macron) and in Western Cree syllabics. p t k t͡s, short vowels ʌ ɪ ʊ, long ɑː iː oː eː. Stress on the last syllable but two, final in words of two syllables. Unpointed syllabics leave length out, and so do we.

Notation (`tools/collapse_crk.py`): the automatic lengthening of stops after a short vowel is not written out.

Sources: Wikipedia (Cree syllabics; Plains Cree language: letters and stress), checked against the dev part of crk_latn_narrow. The voicing of stops between
vowels and the secondary stress it describes are not written.

Numbers: the Wiktionary number module and Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Plains Cree" (J. Okimâsis
and A. Wolvengrey): ayiwâk before the unit, kêkâc "nearly" for 19, 29 … 99; hundreds and thousands with the counting form nîswâw. From
1,000,000 on numbers are read in English.

## Scores

Gold: crk_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 128 | polyg2p | 75.8% / 4.2% | 98.4% / 0.4% |
| test | 31 | polyg2p | 83.9% / 3.8% | 100.0% / 0.0% |
