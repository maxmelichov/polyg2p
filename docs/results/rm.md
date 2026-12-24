# Romansh (`rm`)

Status: indicative (25 words of gold). Rule file `data/rules/rm.rules`: Rumantsch Grischun, the common written standard: *tg* and *ch* before a, o, u `tɕ`,
*g* before e, i `dʑ`, *tsch* `ʧ`, *gl gn* `ʎ ɲ`, s before a consonant `ʃ ʒ`, final devoicing, weak a `ɐ`, weak e `ə`.

Sources: Wikipedia "Romansh language" (it describes mainly Sursilvan); Wiktionary (number words, Rumantsch Grischun), Romansh
Wikipedia (duatschient, traimilli, milliuns, milliardas). What is special to
Rumantsch Grischun is from general knowledge.

Numbers: the Wiktionary translations of the English number words for Rumantsch Grischun (tschintg, otg, diesch, ventg); Chan's list is of
another variety. Hundreds above 200, milliun and milliarda by the same pattern.

## Score (Wiktionary `rm`, 25 words from five varieties; espeak-ng has no Romansh voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 21 | 42.9% / 21.9% | 71.4% / 6.7% |
| test (once, 2026-12-22) | 4 | 0.0% / 36.8% | 25.0% / 15.8% |

`tools/collapse_rm.py` folds the notation of the palatal affricate, of weak and long vowels. This is a check, not a score.

## Known gaps

* *sch* between vowels is `ʒ`; in the *nascher, crescher* family it is `ʃ`, known only for the listed verbs. s after a consonant is `s`.
* Sursilvan, Sutsilvan, Surmiran, Puter and Vallader have their own spellings and vowels (ü, ö are read, nothing else is specific).
* Vowel length is automatic and not written; closed e and o under stress are not distinguished.
