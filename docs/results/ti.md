# Tigrinya (`ti`)

Rules only (`src/ti.rs`), no lexicon or model. Input is Ge'ez script (fidel); output is plain IPA. It is Amharic's
engine ([am.md](am.md)) with the Tigrinya reading of the letters; the fidel table, the punctuation pass and the sentence
pass are `am.rs`'s.

## What differs from Amharic

1. Rows: `ሐ` `ħ`, `ዐ` `ʕ` (a consonant, not a vowel carrier), `ኸ` `x`, `ቐ` `xʼ`, `ቘ` `xʼʷ`, `ዀ` `xʷ`; `ኀ` stays `h`.
2. First order `ɐ`, and no guttural takes `a` there: `አ` `ʔɐ`, `ኣ` `ʔa`, `ሐ` `ħɐ`, `ዐ` `ʕɐ`.
3. The glottal stop is written word-initially too (no Tigrinya word starts with a vowel); a final bare `እ` after a vowel is `ʔ` only.
4. `n m x ʃ` (the suffixes `-ን -ም -ኽ -ሽ`) never close a final cluster, and neither do `tʃ ħ ʕ ʔ xʼ sʼ z`, which the gold writes
   with `ɨ` before them (`ሓርሽ ħarɨʃ`, `መፍትሕ mɐftɨħ`); a guttural (`h ħ ʕ ʔ`) opens none. The Amharic cluster word list and the
   perfective endings are not carried over.
   A bare `x` takes the vowel before it (`ንስኻ nɨsɨxa`, `ፍሽኽታ fɨʃɨxta`; five of five dev words, none the other way).
   The sixth-order `እ` is a bare `ʔ` like any bare consonant (`ምእሳር mɨʔsar`), and a carrier with a vowel keeps its stop after a
   consonant (`መልኣኽ mɐlʔax`).
5. Proclitics for the three stems kept from Amharic's `STEMS` list: `ን ብ ዝ ከ ዘ` (`ክልተ`, `ሽድሽተ`, `ኤርትራ`).
6. Digits and symbols are not read (Tigrinya number words are not tabulated here): they are word boundaries.

Gemination is not written in fidel and is not predicted: no sourced Tigrinya table exists and none is guessed.
Spirantisation of `k`/`q` after a vowel is not written either and not predicted.

## Parity with the reference Python implementation, and the epenthesis fix

`ti_g2p.py` (v1, 2026-11-28) is the Python implementation this port followed. The first merged version (`4f5df10`), after
the trainer's `normalize_text`, equalled it byte for byte on 1,727 sentences of running text, all 917 distinct Wiktionary
words, 270,756 generated words and 20,000 random Ethiopic lines. The two error classes below were then fixed in the engine
only, as general rules read off the dev words, so the Python is no longer the reference for them. Every other language's
output is byte-identical to `origin/main` before and after (33 languages, 3,119 lines each).

Fixed: (1) a carrier after a consonant lost its stop and a sixth-order `እ` took `ɨ` where the gold keeps a coda stop;
(2) `ɨ` placement around `x` and at the end of a word (rule 4 above).

## Evaluation (Wiktionary, kaikki.org extract; CC BY-SA, evaluation only)

`tools/ti_eval.py`. Gold: the entry's IPA where it has one (27 words), else its romanization read into IPA by a fixed table
(a transliteration, so this measures agreement, not pronunciation). Both are scored without length and with the glottal stop.
Split by `md5(word) % 2`; the 27 IPA words are dev whatever their hash, because the rules were tuned on them.

| set | words | PER | word accuracy |
|---|---|---|---|
| dev (`tests/ti_kaikki_dev.tsv`), IPA gold | 27 | 1.3% | 25/27 |
| dev, romanization gold, before the fix | 457 | 2.0% | 414/457 |
| dev, romanization gold, after the fix | 457 | 0.9% | 436/457 |
| **locked test** (`tests/ti_kaikki_test.tsv`, sha256 `98c90f29...`, scored once) | 415 | **2.00%** | 382/415 |

Gate: PER <= 3% on the locked test: passed, scored once, with the first version. That test is spent and was not scored again
after the fix; the fix is measured on dev only (it was fitted there), and no unused pronunciation words exist to cut a fresh test. The test file is romanization gold only, so its PER is agreement with
Wiktionary's transliteration; the real pronunciation error is not measured by any set this size.

Letter table, eval only: every one of the 298 fidel read alone against HornMorpho's `ti_conv_ipa.txt` (Gasser):
`tools/ti_eval.py table`, 0 differ (the table writes the first order `ɛ`/`ə`, the engine `ɐ`; the Wiktionary IPA writes `ɐ`).

Running text: the 1,727 sentences and 20,000 random Ethiopic lines produce no symbol outside the 256-slot
vocabulary and no panic (`tests/ti.rs`, `tests/fuzz_panic.rs`).

## Known misses (dev, not changed)

* Loans and clusters the syllabifier does not get: `ፕሮጀክት` gold `prodʒɐkt`, ours `pɨroʤɐkt`; `ሚኒስትሪ`; `ፊልም`.
* One-off `ɨ` before an affricate or ejective (`ምጅማር`, `ምፍጻም`, `ምቕማጥ`): too few words to make a rule.
