# Afrikaans (`af`)

Rules only (`src/af.rs`), no lexicon or model. Notation follows espeak-ng's `af` voice (`ɐ` short a, `ɑː`, `ə`, `œ`, `iə`,
`ʊə`, `œy`, `x` for g, stress `ˈ` before the vowel). Afrikaans is the hardest of this batch for a rule engine: vowel
quality depends on the syllable (open or closed) and on stress, and compound words carry a second stress the spelling
does not show.

## Accuracy vs Wiktionary (WikiPron `afr_latn_broad_filtered.tsv`)

`tools/eval_acc.py af --words <lower-case gold words>` with `tools/collapse_af.py` (folds the gold's glide marks `ʊə̯ ɪə̯ œʏ̯ ɛi̯`,
`χ`/`x`, `ɦ`/`h`, `ɑ ɐ a`, `ɛ æ`, `ɔ`, `ɪ`, `œy`/`œi`, length and stress). Proper names are excluded (the gold respells
them); the word list is the 1 961 lower-case entries.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| lower-case gold (1 961 words, uniform) | 84.6% | 3.6% | 84.2% | 4.4% |

The rules were adjusted while reading this same gold (in-sample; no held-out set), so the margin over espeak is not a
real gain: **parity**, not an improvement. The remaining misses fall into groups that rules alone do not settle:

- compounds: the second member keeps its own stress (`bandopnemer` `bantɔpniəmər`), so a short `e` or `o` inside it reads
  long or full where the rules reduce it; no compound splitter is included;
- schwa vs `ɛ` in unstressed closed syllables (`adres`, `boeket` against `-el -er -en`);
- the prefixes `be- ge- ver-` are guessed from the letters after them (an onset test plus a short exception list:
  `beter`, `besig` ...), the gold contradicts some (`besig` `biəsəx`);
- `n`+`g` across a morpheme border (`aangaan`), final `d` after `n` (`donder` `dɔnər` drops it in the gold), `-ig` as `əx` or `ix`;
- loan words and names.

## Rules in short

Single vowel letters: open syllable (one consonant then a vowel) long (`a` `ɑː`, `e` `iə`, `o` `ʊə`, `u` `y`) when stressed, short
otherwise (`ɐ ɛ ə ɔ œ`); `i` is `ə` when closed. Digraphs and trigraphs as listed in the module header (`eu ui ou ei ie oe`,
`eeu ooi oei aai`, `eë ië oë oeë`). `g`/`ch` `x`, `v` `f`, `w` `v`, `sj` `ʃ`, `-tjie` `ki`, `ng` `ŋ`; `b d` become `p t` at the end of a
word and before a consonant (not after `r`). `'n` is `ə`. `cardinal`: `een en twintig`, `honderd en een`, `duisend`.
