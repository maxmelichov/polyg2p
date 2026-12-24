# Latin (`la`): classical restored pronunciation

Rules only (`src/la.rs`). **Which Latin:** the classical restored pronunciation, which is what
espeak-ng's `la` voice and WikiPron's `lat_latn_clas` file use (`c` always `k`, `v` `w`, `ae` `aɪ`,
`qu` `kw`, `ecclesia` ɛkːlˈɛsɪa). Ecclesiastical Latin is not provided.

Notation is espeak's: short lax vowels `a ɛ ɪ ɔ ʊ` (plain text has no macrons; only a stressed penult
known to be long is written long), diphthongs `aɪ aʊ ɔɪ ɛʊ ʊɪ`, `ŋ` before a velar and in `gn`, `ŋɡw` for `ngu`, `ks` x, `pʰ tʰ kʰ` for
`ph th ch`, `j` / `jj` for the consonantal i, `Cː` for doubled stops and two letters for doubled
sonorants/fricatives. Two things espeak does not do are done: `b` before `s t` is `p` (`absum`) and
the prefix `ad-` assimilates (`adsentor` -> assentor). Stress is the classical penultimate rule with
the quantity decided from the spelling (heavy = diphthong, or a vowel before two consonants other than
stop + liquid, `x z` count as two): `puella` pʊˈɛlla, `civitas` kˈɪwɪtas. The quantity of an open penult
comes from morphology (`data/la_quantity.txt`, own work): endings (-amus, -arum, -ebat, -ilis, -icus), stems
with a long vowel (amīc-, fortūn-), and the conjugation of -ere and -imus (`habere` habˈeːrɛ, `capere`
kˈapɛrɛ). A long stressed penult is written long: `amicus` amˈiːkʊs. Macrons in the text always win.
Free-standing Roman numerals of two letters or more in standard form (`MMXXIII`, `XIV`) are read as numbers; a
single letter is an abbreviated first name (`M.` Marcus).

## Accuracy vs Wiktionary (WikiPron `lat_latn_clas_narrow.tsv`)

`tools/eval_acc.py la --words` on the 6 897 plain-letter headwords, with `tools/collapse_la.py`. The
gold headwords have no macrons, so vowel length and the lax/tense quality tied to it are not
predictable from them; the collapse therefore **does not score vowel length or quality**, nor the
word-final m (a nasalised vowel in the gold), nor gemination: it scores the consonants, the
diphthongs, the vowel letters and the syllable count. `wordfreq` has no Latin list.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| all plain-letter gold headwords (6 897, uniform) | **96.7%** | 0.5% | 95.0% | 0.8% |

Remaining mismatches: the consonantal i after a prefix (`abiectus` abjektus), Greek-loan `ou`
(`acoustica`), `h` between vowels. Stress is not in this gold.

The frequency-weighted figure from `tools/eval_acc.py la` (559 words: polyg2p 89.6%, espeak 90.6%) is weighted by wordfreq's Italian fallback list, since wordfreq has no Latin list; treat it as indicative only.

## Stress, 2026-12-22

Before, an open penult was always read short (amicus ˈamɪkʊs). Measured on the Latin entries of the kaikki.org
Wiktionary extract (CC BY-SA, evaluation only), split by sha256(word) % 5: bucket 0 is the test part, scored
once; rules were tuned on the rest. "Stress" = the stressed vowel and the consonants after it.

| set (n) | measure | before | now | espeak |
|---|---|---|---|---|
| Wiktionary, dev (57 484) | segments | 96.6% | **97.4%** | 94.7% |
| Wiktionary, dev (57 484) | stress | 68.2% | **93.9%** | 67.0% |
| Wiktionary, dev (57 484) | both | 66.6% | **91.9%** | 64.8% |
| Wiktionary, dev (57 484) | both, by frequency | 94.2% | **99.6%** | 93.8% |
| Wiktionary, test (14 217) | segments | 96.8% | **97.6%** | 94.9% |
| Wiktionary, test (14 217) | stress | 68.7% | **93.6%** | 67.4% |
| Wiktionary, test (14 217) | both | 67.2% | **91.7%** | 65.3% |
| Wiktionary, test (14 217) | both, by frequency | 94.6% | **99.4%** | 94.5% |

Frequencies are word counts in the Latin Tatoeba sentences.

The scorer now also folds three spellings of the gold (n before s, f written as a nasal vowel; ʊj = ʊɪ; ɦ = h).
This raises both systems, so the WikiPron rows above are not comparable with these:

| set, new scorer | before | now | espeak |
|---|---|---|---|
| 559 frequent words, Italian weights | 96.0% | 96.0% | 97.0% |
| all 41 851 headwords, uniform | 97.0% | **97.7%** | 95.6% |

Known gaps: forms whose quantity differs by meaning (`legere` read / they read, `populus`), proper names, and
function words, which keep their stress in running text (espeak leaves monosyllables like `et`, `in` unstressed).

2026-12-22, later: `gu` before a vowel is ɡw at the start of a word too (guerra, Guinea; WikiPron writes ɡʷ in all 18 such words) and the g of
an initial gn is silent (gnatus, gnome; n in all 23). The scorer keeps a vowel pair apart where the gold marks a syllable break between
its vowels, which raises both systems or neither. `--text` weights by a real Latin text instead of the Italian list:

| set | before | now | espeak |
|---|---|---|---|
| 559 frequent words, Italian weights | 96.0% | **97.1%** | 97.0% |
| 1 452 words of the Latin Tatoeba sentences, weighted by count | 100.0% | 100.0% | 99.8% |
| all 41 851 headwords, uniform | 97.7% | **97.9%** | 95.6% |

## 2026-12-23: faults of the text pass

etc. i. e. e. g. and the praenomina before a name (M. Marcus, C. Gaius).
