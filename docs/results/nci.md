# Classical Nahuatl (`nci`)

Traditional spelling (c / qu, cu, hu, z, tz, h for the saltillo). Macrons are read when written; without them all vowels are short, since the usual spelling leaves length out. Penultimate stress. Also the reader for the macrolanguage code nah.

Notation (`tools/collapse_nci.py`): vowel length is folded (the headwords have no macrons), and the voiceless allophones of l, w, n at the end of a syllable in the narrow lines.

Sources: Spanish Wikipedia "Náhuatl clásico" (table of letters with sounds); checked against the dev part of nci_latn_broad and
nci_latn_narrow.

Numbers: the vigesimal count of the Wiktionary number module and the Wikipedia page "Classical Nahuatl grammar" (cempōhualli 20, centzontli
400, cenxiquipilli 8000; on- / om- before a unit, īpan before a smaller group) to 3,199,999; larger numbers are read digit by digit.

## Scores

Gold: nci_latn_broad nci_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 1797 | polyg2p | 16.4% / 21.8% | 92.9% / 1.2% |
| dev | 1797 | espeak | 6.3% / 30.8% | 81.9% / 3.9% |
| test | 453 | polyg2p | 13.5% / 22.7% | 91.2% / 1.7% |
| test | 453 | espeak | 6.0% / 31.8% | 81.0% / 4.2% |
