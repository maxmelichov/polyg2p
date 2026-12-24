# Saraiki (`skr`)

Rules in `data/rules/skr.rules` on the common part in `hnd.rules`: Perso-Arabic script with `ٻ ڄ ݙ ڳ ݨ` (ɓ ʄ ɗ ɠ ɳ), voiced aspirates kept, no tone, stops and s
doubled after a stressed short vowel, stress by weight. Written vowel signs are read; in bare text a missing vowel is `ə` and `ی و` get their most
frequent value. Numbers 0 to 99 from a list, then `سو ہزار لکھ کروڑ`.

**Score.** Reference: Wiktionary (WikiPron `skr_arab_broad`, evaluation only), development part, 248 words: **66.1%** of the words, 8.9% phone errors (57.7%, 11.9% before 2026-12-23) with the
folds of `tools/collapse_skr.py` (notation of dentals, length of a, v / ʋ, nasal before a stop); 33.5% without them. Most of the gain is number words
without their signs (`اکتی چتالی پینتی`), which are now read as the number list has them and make up a good part of these words. The rules were written on two thirds of the words
(55.2% to 64.5%); the third that was not looked at went from 63.2% to 69.7%.

Sources: Wikipedia "Saraiki alphabet", "Saraiki language" (after C. Shackle); English Wiktionary, number list for Saraiki.

## Known gaps

* No openly licensed text or word list with the vowel signs was found (searched 2026-12-23): the lexemes of Wikidata (CC0) have about ninety entries, most of them bare.
* `ɪ` and `ʊ` that are not written are read `ə`: more than half of the phone errors. `ی` as iː eː ɛː and `و` as oː uː are guessed.
* Doubling of l, n and r is not in the script and not written. The spelling of the decimal word is Urdu.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **47.5%** of 61 words, 12.6% phone errors (without the folds of `tools/collapse_skr.py`: 24.6%).
