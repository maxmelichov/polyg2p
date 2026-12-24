# Hopi (`hop`)

Third Mesa Hopi in the spelling of the Hopi Dictionary: u ɨ, ö ø, v β (p at the end of a syllable), r ʐ, ky c, q the back k. The falling tone (grave accent) is ˥˩; level tones are not written. Stress by the rule given in Wikipedia.

Indicative only: 12 public words, half of them film titles. Most vowels, tones and the stress rule rest on the descriptions.

Notation (`tools/collapse_hop.py`): q/k̠, ø/œ, tone.

Numbers: 1 to 100 are the published forms; larger ones digit by digit, zero as "qa hìita" (nothing).

The spelling of the printed Bible (`ṅ`, `k̇`, macrons) is read too; no key to it was found, its acute is taken as the stress.

Sources: Wikipedia (Hopi language); P. D. Seaman in "Numeral Systems of the World's Languages" (Chan, Numeralbank copy).

## Scores

Gold: hop_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 10 | polyg2p | 70.0% / 9.9% | 90.0% / 1.4% |
| test | 2 | polyg2p | 50.0% / 22.2% | 50.0% / 22.2% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
