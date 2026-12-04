# Latin (`la`): classical restored pronunciation

Rules only (`src/la.rs`). **Which Latin:** the classical restored pronunciation, which is what
espeak-ng's `la` voice and WikiPron's `lat_latn_clas` file use (`c` always `k`, `v` `w`, `ae` `aɪ`,
`qu` `kw`, `ecclesia` ɛkːlˈɛsɪa). Ecclesiastical Latin is not provided.

Notation is espeak's: short lax vowels `a ɛ ɪ ɔ ʊ` (every vowel is read short, since plain text has no
macrons), diphthongs `aɪ aʊ ɔɪ ɛʊ ʊɪ`, `ŋ` before a velar and in `gn`, `ŋɡw` for `ngu`, `ks` x, `pʰ tʰ kʰ` for
`ph th ch`, `j` / `jj` for the consonantal i, `Cː` for doubled stops and two letters for doubled
sonorants/fricatives. Two things espeak does not do are done: `b` before `s t` is `p` (`absum`) and
the prefix `ad-` assimilates (`adsentor` -> assentor). Stress is the classical penultimate rule with
the quantity decided from the spelling (heavy = diphthong, or a vowel before two consonants other than
stop + liquid, `x z` count as two): `puella` pʊˈɛlla, `amicus` ˈamɪkʊs, `civitas` kˈɪwɪtas.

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
(`acoustica`), `h` between vowels. Stress is not in the gold and the heavy/light call for an
open penult with a long vowel (`amīcus`) cannot be made without macrons: stress is unmeasured here.

The frequency-weighted figure from `tools/eval_acc.py la` (559 words: polyg2p 89.6%, espeak 90.6%) is weighted by wordfreq's Italian fallback list, since wordfreq has no Latin list; treat it as indicative only.
