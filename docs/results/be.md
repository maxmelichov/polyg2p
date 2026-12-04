# Belarusian (`be`)

Rules only (`src/be.rs`), Cyrillic script (narkamaŭka). Soft consonants before е ё ю я і ь, hard `ж ч ш ц р`,
`дз`/`дж` affricates, *dzekanne*/*cekanne* (`дзень` dzʲɛnʲ), `г` `ɣ` (soft before a soft vowel), `ґ` `ɡ`, `ў`
`w`, iotation, regressive voicing assimilation (в does not trigger it) and final devoicing, з/с taking
the place of a following ж ш ч дж, softness assimilation before a soft л н с з ц, geminates (`жыццё`).
Notation is the broad Wiktionary one (`a ɛ i ɨ`, `ɣ x ɫ`, `ʐ ʂ`), not espeak's: espeak's `be` voice
ships without its dictionary and writes `ɑ` and a retroflex `ɭ`.

## What the module does not do: akanne and jakanne without a stress mark

The spelling does not mark stress and no free Belarusian stress lexicon is built in. A word is
therefore read **as spelled** (о `o`, е `ɛ`, no stress mark) unless it has one vowel or an explicit
stress mark (U+0301 over the vowel, or `ё`): only then are *akanne* (unstressed о -> `a`) and *jakanne*
(unstressed е -> `ʲi`) applied and the stress mark written. Reducing on a guessed (penultimate) stress was
tried first and scored 56% against the gold; reading as spelled scored 81% before the other fixes. For a
real Belarusian voice this is the main gap: text without marks is read with the wrong vowels in
unstressed о/е/я syllables, and a stress source (an accented lexicon, `uk.rs`-style ending statistics
from Wiktionary accents, or a trained stress model) is the missing part.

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
