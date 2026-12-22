# Belarusian (`be`)

Rules only (`src/be.rs`), Cyrillic script (narkamaŭka). Soft consonants before е ё ю я і ь, hard `ж ч ш ц р`,
`дз`/`дж` affricates, *dzekanne*/*cekanne* (`дзень` dzʲɛnʲ), `г` `ɣ` (soft before a soft vowel), `ґ` `ɡ`, `ў`
`w`, iotation, regressive voicing assimilation (в does not trigger it) and final devoicing, з/с taking
the place of a following ж ш ч дж, softness assimilation before a soft л н с з ц, geminates (`жыццё`).
Notation is the broad Wiktionary one (`a ɛ i ɨ`, `ɣ x ɫ`, `ʐ ʂ`), not espeak's: espeak's `be` voice
ships without its dictionary and writes `ɑ` and a retroflex `ɭ`.

## Stress and akanne (2026-12-22)

Belarusian spelling writes *akanne* and *jakanne* (вада́ / во́ды, зямля́ / зе́млі), so an unstressed о е э that is still written
keeps its vowel; earlier versions reduced it again. What the spelling leaves out is the stress. It comes from, in order: an explicit
mark (U+0301), `ё`, a single written `о` in a word of up to three vowels, 193 hand-written frequent words (`STRESS_TABLE`), and a
character n-gram classifier with an exception list (`data/be_stress.bin`, 2.2 MB, compiled in), converted from the Belarusian
accentor of silero-stress (MIT, see `NOTICE`) by `tools/stress_ngram_export.py`.

New reading rules: infinitive or finite form of вучыць / вучыцца and similar pairs after a governing verb, рукі / бацькі / музыкі by
context; prepositions voice, soften and assimilate with the next word (`з татам` s tˈatam); не, без -> `nʲa`, `bʲas` before a first
stressed syllable; і -> `ɨ` after a hard consonant; -сцк- -> `sk`; hushers before ц and in -шся; `ґ` in the listed roots.

`tools/stress_eval.py` counts words of two or more vowels whose stressed vowel is right. Every set was cut by sha256 of the item
(one fifth = test) before it was read; the sets are CC BY-SA or LGPL and used for evaluation only.

BE_TABLE

Before this change no stress was written on words without a mark, so the first column counts only words with one possible place.

## Accuracy vs Wiktionary (WikiPron `bel_cyrl_narrow.tsv`)

`tools/eval_acc.py be --words` with `tools/collapse_be.py` (folds dental/palatal marks, ɫ/l, ɣ/ɦ, hushers,
the affricate series, ɑ/a, ɛ/e, geminates). The gold covers Belarusian words, names and loans with
inconsistent reduction (many entries are written unreduced), so it does not test akanne.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold (594, frequency-weighted) | 99.7% | 0.3% | 99.7% | 0.5% |
| all lower-case Cyrillic gold headwords (6 618, uniform) | **93.3%** | 1.0% | 91.9% | 1.2% |

Treat the numbers as "reading as spelled, with the consonant rules right", not as the accuracy of a
spoken Belarusian reading.
