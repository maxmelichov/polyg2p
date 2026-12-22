# Pannonian Rusyn (`rsk`)

Rule file `data/rules/rsk.rules`, no lexicon. Notation: palatal `c ɟ ɲ ʎ` for ть дь нь ль (also by assimilation), `ɦ` г, `w` for в in
the coda, final devoicing and regressive voicing, stress on the penult (`ˈizm̩` for -изм).

Source: Wikipedia "Pannonian Rusyn" (inventory, stress, voicing, orthography); numerals from Wiktionary's list.

| WikiPron `rsk_cyrl_narrow`, uniform | n | word acc | PER |
|---|---|---|---|
| dev (2026-12-22) | 5 391 | 99.2% | 0.1% |
| test, scored once | 1 296 | 99.0% | 0.2% |

Broad fold only. Half of the remaining differences are `ŋ` before к ґ, which the gold writes in some words only. The gold has
no stress marks. espeak-ng has no Rusyn voice.

Gaps: the few words with irregular stress (interjections, pronouns in -шик); proclitics that take the stress (`до нас`); the
gold's extra sibilant in `вчас`, `вчера` (`fʃtʃ`) is not written.

Scored once, before commit ceb4740. Changed since (dev 99.2% -> 99.2%): `[abbrev]` added (in that commit already); `€` read as евро, the
form of the Pannonian Rusyn Wikipedia.
