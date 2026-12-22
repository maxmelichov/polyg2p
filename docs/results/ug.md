# Uyghur (`ug`, Latin script `ug-latn`)

Rule files `data/rules/ug.rules` (reformed Arabic script, which writes all vowels) and `data/rules/ug-latn.rules` (ULY).
Broad transcription of the standard language: ە = `ɛ`, ى = `i`, خ = `χ`, ئ = `ʔ`, devoicing of final b d ɡ, final stress (the
particle -مۇ is unstressed).

Gold: WikiPron `uig_arab_broad` (CC BY-SA, evaluation only), 2026-12-22.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER | espeak-ng `ug` lang acc / PER |
|---|---|---|---|---|
| dev | 2 137 | 98.2% / 0.3% | 99.3% / 0.1% | not measured |
| test | 508 | 97.4% / 0.4% | 99.0% / 0.2% | 18.7% / 24.8% |

The gold is close to a letter-by-letter transcription, so this score says that the table is right, not that casual speech is
covered. The one fold is ف as `f` or `p`. The Latin file gives the same reading as the Arabic one on 97% of 3 865 Wiktionary
romanisations; the rest are affixes, letters and non-standard spellings.

Known gaps: the back allophone of ى, devoiced vowels, lenition of k q in codas, dropped r l, non-final stress of long vowels.
