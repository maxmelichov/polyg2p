# Awadhi (`awa`)

Rule file `data/rules/awa.rules`, Devanagari. Modern prose of Lucknow, Faizabad and Nepal.

**Score.** Reference: Wiktionary's transcriptions (evaluation only), the ASJP list (CC BY 4.0; no length, tone or aspiration) and the
Linguistic Survey of India (CC BY 4.0, github.com/lexibank/lsi) with Wiktionary's spelling, joined by meaning (`tools/concept_gold.py`), so
some pairs are different words or forms. Only 18 words, too few to keep some apart: all were seen while the rules were checked. 9 of the 18
are read as the reference has them after the folds of `tools/collapse_awa.py`.

* The inherent vowel `ə` is dropped at the end after one consonant or a cluster a syllable can end with, and between
  VC and CV from the right, the same rule as Hindi.
* `ए ओ` are short before two consonants; `श ष` = `s`, `ण` = `n`, `ऐ औ` = `əɪ əʊ`. Final short `i u`, voiceless in slow speech, are `ɪ ʊ`.

Checked by reading: 253 Tatoeba sentences. No letter is dropped and every symbol is in the vocabulary.

Sources: en.wikipedia.org Awadhi_language (read 2026-12-22): sounds, short e and o, voiceless final vowels. The loss
of vowels is that of the Awadhi list of the Survey (`bokᵃrā`, `murᵃgā`, a raised letter for a vowel hardly heard); the stress is not from a source. Number words: M. Shaikh and F. C. Southworth in
E. Chan, "Numeral Systems of the World's Languages" (up to 30, the tens, 100, 1000; "similar to that of Hindi"); 0 and
31 to 99 from UniNum (Ritchie et al. 2019, Numeralbank copy). The word for & is from Tatoeba; decimal, minus and the
other symbols are the Hindi words
of Unicode CLDR.

Not checked by a native speaker; the first things to look at are the numbers between 31 and 99 and final short vowels.
