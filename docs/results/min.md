# Minangkabau (`min`)

Rules in `data/rules/min.rules`, Padang variety. `k` at the end of a syllable is ʔ; `ia ua ea oa` in the last syllable are iə uə eə oə, `uih` ujh. When the two
vowels are the whole word (`bia`, `buah`, `paik`, `bau`) they are two syllables, i a, u a, a i, a u. `abaik XX` is read with the number word, 107 `saratuih tujuah`.

Sources: "Pedoman Umum Ejaan Bahasa Minangkabau" (1990) and "Tata Bahasa Minangkabau", ch. 3 (id.wikisource.org); Wikipedia "Minangkabau language"; numbers: Wiktionary, appendix of Minangkabau cardinal numerals, and UniNum (Ritchie et al. 2019, CC BY 4.0) (zero, juta, milyar).

## Scores

Gold: Wiktionary transcriptions (few: a rough figure).

`tools/eval_rules.py min`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_min.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_min | dev (32) | polyg2p | 68.8% / 9.5% | 93.8% / 4.8% | 55.0% of 20 |
| wikt_min | test (10) | polyg2p | 40.0% / 12.3% | 70.0% / 5.3% | 28.6% of 7 |

## Known gaps

* The scores are from before the reading of words with two vowels only; the gold list was not at hand to score it again.
* Stress is on the penult; the entries are split between the penult and the last syllable.

2026-12-23: `k` before the hyphen of a doubled word is ʔ, and `ia ua ea oa` before it are `iə uə eə oə` (`anak-anak anaʔˈanaʔ`, `duduak-duduak`).
