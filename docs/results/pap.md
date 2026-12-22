# Papiamento (`pap`)

Status: unmeasured. No public word list with pronunciations was found, so there is no score. Rule file `data/rules/pap.rules`: the phonemic spelling of
Curaçao and Bonaire; the Aruban letters *c, qu, -cion, -sion* are read too. `è ɛ`, `ò ɔ`, `ù ʏ`, `ü y`, `ei ɛj`, `ou ɔw`, g is `x` before e and i,
final n is `ŋ`.

Sources: Wikipedia "Papiamento orthography" and "Papiamento"; Omniglot (number words). Further reading (not consulted): Kouwenberg and
Murray, *Papiamentu* (1994). No word list is shipped.

## Check against espeak-ng (agreement, not accuracy)

On the 1485 most frequent words of random Wikipedia articles, 2026-12-22, after folding notation: the segments agree in 88.7% of the words,
segments and stress in 83.4%. Most differences are the plural *-nan* (stress of the noun kept here: *mˈuchanan*), `ə` in unstressed *-el, -er*, and
`ɛj ɔw` against espeak's `ei ou`.

## Known gaps

* The two tones are not written. Two-syllable verbs, which have two even beats, get the stress on the first syllable.
* Dutch names and words in Dutch spelling (*schrikkeljaar*) are read letter by letter.
