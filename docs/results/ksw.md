# S'gaw Karen (`ksw`)

Rule file `data/rules/ksw.rules`, Myanmar script. The script was made for the language and is regular. Status: indicative.

Numbers: the Wiktionary entries (တၢ, ခံ … တဆံတၢ 11, ခံဆံ 20, တကယၤ 100, ကထိ 10³, ကလး 10⁴, ကလီၢ် 10⁵); the order as in Chan's "Numeral Systems
of the World's Languages" (Numeralbank copy), "Sgaw Karen" (M. Wannemacher), to 2000.

## Accuracy (WikiPron `ksw_mymr_broad.tsv`)

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 142 | 11.3% / 41.9% | 57.7% / 13.9% |
| test | 42 | 0.0% / 83.7% | 69.0% / 15.7% |

`broad` folds only notation marks, `lang` also `tools/collapse_ksw.py`. espeak-ng has no voice for the language. The test split was scored once.
**The tones are not measured**: the gold writes them in three notations for different dialects, so `lang` leaves out tones,
breathy voice and the final glottal stop. 
**By notation** (2026-12-23, development words, `lang` fold; a word with entries in two notations counts in both):

| notation of the entry | n | right |
|---|---|---|
| superscript digits | 45 | 80% |
| Chao letters | 8 | 8 of 8 |
| accents, with a̰ for the reduced vowel | 105 | 39% |

The entries with accents describe another variety: ု is u there like ူ, a vowel stands inside kl pl bl (kʰa̰l-), ၢ is ɛ, ပှ is pw. The file keeps ɨ, kl and ə of the published descriptions and is
not changed for them, nor is the fold.

## Known gaps

* The pitches (no sign ˥, ၤ ˧, ၣ် ˩, ၢ် ˥˩, း ʔ˧, ာ် ʔ˩) follow the descriptions on Wikipedia and differ by dialect.
* The words for 100, 1000 and 10 000 come from no source that was opened; a native speaker should check them.
