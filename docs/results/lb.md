# Luxembourgish (`lb`, also `ltz`)

Rules only (`src/lb.rs`), no lexicon. Digraphs and trigraphs (`sch tsch ch ng nk qu tz ie ue ei ai au ou`),
long vs short vowels by syllable structure (open or word-final: long; before a cluster or doubled consonant:
short), `ch`/`g` as `ç` after a front vowel and `χ` after a back one, `z` `ts`, `w` `v`, initial `sp st`
`ʃp ʃt`, final devoicing, `r` `ʁ`, first-syllable stress. espeak-ng's `lb` voice is not followed (it writes `ɕ`
for `ch`, `ʀ` for r, and mis-reads many words).

## Accuracy vs Wiktionary (WikiPron `ltz_latn_broad.tsv`): weak evidence

`tools/eval_acc.py lb --words` on the 3 849 headwords with only Latin letters and Luxembourgish diacritics,
with `tools/collapse_lb.py`, which is very generous: it folds ë/e/ə/ɐ/æ as one reduced class, r variants, the
dorsal fricatives, length, voicing of final obstruents and geminates, because the gold mixes the conventions
of its contributors.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| gold headwords (3 849, uniform) | 73.7% | 6.2% | 66.5% | 7.6% |

A word counts as right when it matches any listed variant. No frequency-weighted set exists (no wordfreq
list for lb), so the number is over a mostly rare-word, loan-heavy gold; read it as indicative only.

## Known gaps (this is the weakest module of the set)

* The eifeler Regel (n-deletion before most consonants) and the n/r assimilations.
* Vowel quality beyond the length rule (`ë` `ə`/`ɜ`, `ä` `æ`/`ɑ`), `g`/`j` palatalisation, the `-ioun`
  `-ieren` French loans (read letter by letter), prefix stress (`be- ge- ver-`), stress on loans.
* Compounds are read as one word (no secondary stress, no devoicing at the seam).
