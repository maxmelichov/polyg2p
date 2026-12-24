# Dari (`prs`)

The Persian of Afghanistan, standard of Kabul. The Persian reading model (`fa.g2p`) writes the vowels the script leaves out, with those of Tehran; `prs-read.tsv`
(`tools/prs_words.py`) gives the words the vowels of Kabul, and `data/rules/prs.rules` the rest: `eː oː` (šēr "lion", dōst) apart from `iː uː`, `aj aw`, `w` for v, `q` and `ɣ` apart, final ه
`a`, short `ɪ ʊ`, the verb's `mē-`, `namē-`, `-ēm`, `-ēd`. Without the model file the output is not usable. ē and ō come from the Tajik spelling (е, ӯ) and from Urdu, but not where only the spelling is alike (این "this", سی "30", دوره dawra: `SAME` in the tool); provinces are listed.
Numbers have the Dari forms (`۱` jak, `۶` ʃaʃ, `۱۳` seːzdah, `۲۰۰` dʊsad, `۱۰۰۰` hazɑːr), به is ba.

**Score.** Development words only: 7,382 single words with a Dari transcription in the English Wiktionary (evaluation only): **71.1%** of the words, 7.1% phone errors, stress right in 97.2% of 3,385; `eː oː` right in 332 of 687 words that
have them, and written in 90 that do not. Of the 5,436 of these words that stand in the Persian sentences: 80.7%, `eː oː` right in 318 of 462. Read as Persian of Tehran the same words score 11%.
The score was measured before the words of `SAME` were taken out. A few words are listed by hand (provinces, موتر, به, numbers) and some of them are among the 7,382: without that list the score is 70.9%.

Sources: C. Miller, "Variation in Persian Vowel Systems" (Orientalia Suecana 61, 2012), section 3 and table 7; Wikipedia "Dari" (after Baker, JIPA 46/2). The listed words: Tajik and Uzbek names of the provinces in Wikidata (CC0), Tajik spelling for به and the numbers, Open Pashto-English Dictionary (CC BY 4.0) for کلکین, `ur-read.tsv` for موتر. The Tajik words are those of the web text in HPLT 2.0 (packaging CC0), `tools/tg_words.py`.

## Known gaps

* The ending `-ē` of "a, one, which" is written like `-ī`; it is `eː` in the words Tajik writes with -е far more often than with -ӣ and more often than without an ending (کسی kasē, چیزی) and `iː` elsewhere. Words spelled alike (شیر lion, milk) have one reading. Sentences are read by a model of Iranian Persian: words only used in Afghanistan (چوکی) can be wrong. A date in digits is read digit by digit.
