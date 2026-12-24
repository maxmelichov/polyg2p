# Dogri (`doi`)

Rule file `data/rules/doi.rules`, Jammu standard, Devanagari. Status: **unmeasured**: no public pronunciation list, no
espeak-ng voice.

**Score.** Reference: the ASJP list (CC BY 4.0; no length, tone or aspiration) and the Linguistic Survey of India (CC BY 4.0) with
Wiktionary's spelling (evaluation only), joined by meaning (`tools/concept_gold.py`), so some pairs are different words or forms. The survey
is older than the loss of h and the voiced aspirates that the file writes as tones. Only 9 words, too few to keep some apart: all were seen
while the rules were checked. 4 of the 9 are read as the reference has them after the folds of `tools/collapse_doi.py`.

* Tones are written as in our Punjabi: a tone letter right after the vowel. `घ झ ढ ध भ` at the beginning of a word are
  `k tʃ ʈ t p` with a low tone (`घर kə˩ɾ`), elsewhere `ɡ dʒ ɖ d b` with a high tone on the vowel before (`दुद्ध dʊ˥dd`).
* `ह` before a vowel is no consonant but a low tone on it (`हत्थ ə˩ttʰ`, `पहाड़ pəˈaː˩ɽ`, `ज्हार dʒaː˩ɾ`); after a vowel, `ह्` and the
  apostrophe are a high tone (`बीह् biː˥`, `पं'जी pə˥ndʒiː`).
* In words from Hindi and Sanskrit `क्ष ज्ञ` are `kʰ ɡ`, and `य व` at the beginning of a word `dʒ b` (`यश dʒəʃ`). The spelling does not show
  where a word is from, so English loans with `य व` are read so too (`वीडियो bˈiːɖɪjoː`), which no source says; only the names of the euro and the yen are excepted.
* The inherent vowel `ə` is dropped as in Hindi; `ऐ औ` = `ɛː ɔː`.

The tones of the numerals agree with U. S. Bahri's transcriptions (in E. Chan, "Numeral Systems of the World's
Languages"): `trí`, `bíí` high, `jàr` low.

Sources: Hindi Wikipedia, डोगरी भाषा: `क्ष य व` (none was found for `ज्ञ` as ɡ);
en.wikipedia.org Dogri_language (read 2026-12-22): sounds, and the tones with their spelling. The loss of
the inherent vowel is that of the Dogri list of the Survey (`bakrā`, `harnī`, `ādmī`); the stress follows Hindi and is not from a source. Number words: AI4Bharat indic-numtowords
(MIT); their tones agree with U. S. Bahri in E. Chan, "Numeral Systems of the World's Languages". Symbols: Unicode
CLDR; decimal, minus, % and ° are the Hindi words of Unicode CLDR.

Known gaps: `घ झ ढ ध भ ढ़` between a short and a long vowel give the low tone (`पढ़ाई pəɽˈaː˩iː`) unless the long vowel ends the
word (`पढ़ी pˈə˥ɽiː`); the article gives the first half of that rule, the exception is an assumption after Punjabi. Not checked by
a native speaker.

**Searched for transcriptions, 2026-12-22.** The English Wiktionary (extract of kaikki.org) has 48 entries, none with IPA. Of the word lists
of github.com/lexibank, asjp, lsi have the language, with one form for each word (a transcription or a spelling, not both). PHOIBLE has no
inventory.
