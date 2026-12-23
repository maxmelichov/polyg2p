# Papiamento (`pap`)

Rule file `data/rules/pap.rules`: the phonemic spelling of Curaçao and Bonaire; the Aruban letters *c, qu, -cion, -sion* are read too. `è
ɛ`, `ò ɔ`, `ù ʏ`, `ü y`, `ei ɛj`, `ou ɔw`, g is `x` before e and i, final n is `ŋ`.

**Score.** Reference: Wiktionary's transcriptions (evaluation only) and the ASJP lists (Wichmann et al. 2022, CC BY 4.0; they tell only
seven vowels apart and write no length, tone or glottalisation) with the spelling of Wiktionary (evaluation only), joined by meaning
(`tools/concept_gold.py`), so some pairs are different words or forms. Only 61 words, too few to keep some apart: all were seen while the
rules were checked. 50 of the 61 are read as the reference has them after the folds of `tools/collapse_pap.py`.

`ui` is *uy* at the end of a word and *wi* before a consonant (`kuida`), `iu` *iw* at the end (`friu`), else *yu*; words in *-el, -en, -er* that
the official text lists with stress on the last but one (`mangel`, `deken`, `koper`) or the last (`poder`, `babel`) follow it, and `Kòrsou`
is stressed on *-sou*, as that text has it.

Sources: *Ortografia di Papiamentu* (FPI), annex of Landsbesluit 2025 no. 196 (gobiernu.cw, in Papiamentu); Wikipedia "Papiamento orthography" and "Papiamento"; Omniglot (number words).

## Check against espeak-ng (agreement, not accuracy)

On the 1485 most frequent words of random Wikipedia articles, 2026-12-22, after folding notation: the segments agree in 88.7% of the words,
segments and stress in 83.4%. Most differences are the plural *-nan* (stress of the noun kept here: *mˈuchanan*), `ə` in unstressed *-el, -er*, and
`ɛj ɔw` against espeak's `ei ou`.

## Known gaps

* Other words in *-el, -en, -er* whose stress the spelling does not show (`-el -er` after b d t k f get the penult, the rest the last syllable).
* The two tones are not written. Two-syllable verbs, which have two even beats, get the stress on the first syllable.
* Dutch names and words in Dutch spelling (*schrikkeljaar*) are read letter by letter.
