# Vietnamese (`vi`)

Rules only (`src/vi.rs`), Northern (Hanoi) standard. A written syllable is parsed into initial +
nucleus + final + tone; there is no lexicon. Notation is espeak-ng's `vi` voice: tones as digits and
`ɜ` right after the nucleus (ngang `7`, huyền `2`, sắc `ɜ`, hỏi `4`, ngã `5`, nặng `6`), `y` for ư,
`e-` for `a` before `ch nh`, `t̪` for `t`, the 40 function syllables espeak leaves unstressed take `ˌ`.

## Accuracy vs Wiktionary (WikiPron `vie_latn_hanoi_narrow.tsv`)

`tools/eval_acc.py vi` with `tools/collapse_vi.py`. The collapse compares the tone *sequence* of a
word (not where in the syllable a source writes it), rewrites the gold's Hanoi allophony to espeak's
spelling (`ə w ŋ͡m` -> `o ŋ`, `a j ŋ̟` -> `e- ɲ`, the glottal stop before vowel-initial syllables is
dropped) and folds c/k, ɓ/b, ɨ/y, tʰ vs t̪.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold (4 207, frequency-weighted) | **99.3%** | 2.1% | 74.2% | 6.8% |
| lower-case gold entries, multi-syllable (25 261, uniform) | **97.2%** | 0.8% | 57.0% | 6.6% |
| every gold entry, with acronyms and names (27 496, uniform) | 96.7% | 1.1% | 55.2% | 7.2% |

Most remaining errors are not Vietnamese syllables: loan words and chemistry terms the gold reads
with its own habits (`adrenalin`, `axit`, `alpha`), where `ph th` and unmarked tones differ.

## Known gaps

* No tone sandhi and no sentence-level reduction beyond the 40 function syllables.
* A token that is not a legal syllable (foreign word, name) is read letter by letter by a fallback
  (`ˈ` + letters), tone 7 unmarked; it is right only for simple loans.
* The gold's Hanoi allophones (`w ŋ͡m`, `k͡p`, palatal glides) are not written, as in espeak.
* Southern and Hue readings are not supported (the file is the Hanoi one).
