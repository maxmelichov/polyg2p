# Aragonese (`an`, also `arg`)

Rule file `data/rules/an.rules`: general pronunciation; the spellings of 1987 (Uesca), 2010 (Academia) and 2023 are all read. Phonemes:
`b d ɡ` also where they are spirants (espeak-ng writes `β ð ɣ`), `ix` after a vowel is `ʃ`, the final *r* of infinitives is kept, *-nt* is `n`.

Sources: Wikipedia "Aragonese language" (orthography table), Wiktionary, number list for Aragonese, and Aragonese Wikipedia (number
words; forms vary by valley, quatre, dotze, decisiete, ueitanta are used here).

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Aragonese", and the Wiktionary entries; the forms vary by
valley (quatre / quatro, ueito / ueit).

## Score (WikiPron `arg_latn_broad`)

| split | words | broad acc / PER | lang acc / PER | espeak-ng broad | espeak-ng lang |
|---|---|---|---|---|---|
| dev | 723 | 85.8% / 2.5% | 97.8% / 0.4% | 51.2% / 10.1% | 51.9% / 9.9% |
| test (once, 2026-12-22) | 179 | 86.0% / 2.2% | 99.4% / 0.1% | 50.8% / 10.1% | 51.4% / 9.9% |

Part of espeak's distance is notation (spirants, `ɪ ʊ` glides). `tools/collapse_an.py` folds glides and the place of n.

## Known gaps

* The gold gives readings with and without the final r (*cantar* `kantˈaɾ`, `kantˈa`); only the first is produced.
* Hyphenated clitics (*comportar-se*) are read as separate words.
