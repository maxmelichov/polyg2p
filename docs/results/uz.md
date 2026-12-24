# Uzbek (`uz`)

Rules only (`src/uz.rs`), Latin script (`oʻ gʻ` with any of the apostrophe characters in use), no
lexicon. `sh ch ng` are digraphs, `ng` is `ŋɡ` before a vowel (`menga`) and `ŋ` elsewhere (`tong`),
`n`+`gʻ` is two sounds (`toʻngʻiz`), `x` is `χ`, `j` is `dʒ`, `y` is `j`, the tutuq belgisi is `ʔ`,
`o` is `ɒ` and `oʻ` is `o`. Stress is the last syllable but for the cases at the end of this page.

## Accuracy: unmeasured (330 gold words)

The WikiPron files for Uzbek are tiny (`uzb_latn_broad.tsv` 345 entries, `uzb_latn_narrow.tsv` 234), so
this is below the 500-word line: the figure below is indicative only, not an accuracy claim.

| set | polyg2p word acc | espeak word acc |
|---|---|---|
| all Latin-letter gold headwords (330, uniform; `tools/collapse_uz.py`) | 96.1% (PER 0.9%) | 39.1% (PER 16.5%) |

The rules were written from the orthography, not fitted to this file, with two exceptions: the `ng`
before a vowel rule and the `ng` + `gʻ` rule came from looking at the first diff. The gold is mostly
place names and loans, so the native vocabulary is not tested.

espeak-ng's `uz` voice was compared and not followed: it writes `a` as `æ` or `ɑ` by a harmony it
applies unevenly, `o` as `ɑ`, `i` as `y`, and leaves a raw `S` for `sh` in some words (`chiroyli`
tSyɾˈɑjɫy), so its 39% is mostly notation. Vowels follow the Wiktionary broad symbols instead.

## Known gaps

* No vowel harmony or reduction (`a` is not lowered, `i` is not centralised).
* Russian loans keep their spelling reading (`Rossiya`, which the gold writes with a Russian reduction).

## Cyrillic script

Text in the Uzbek Cyrillic alphabet is transliterated to the Latin one before it is read (`uz::cyrillic_to_latin`, the
official letter correspondence; `е` is `ye` at the start of a word and after a vowel or a sign). Before 2026-12-15 it
was dropped. Each of the 327 gold words of the 2026-12-15 audit, written in Cyrillic, now reads exactly as its Latin
spelling (327/327; before: 324 empty outputs).
Letters of the neighbouring Cyrillic alphabets that turn up in Uzbek text (`і ї є ґ ҷ ӣ ӯ ү ұ ө ә ң ҡ ҫ`, in names and in
Tajik or Kazakh spellings) are read as the nearest Uzbek letter instead of being dropped inside the word
(`Садиківна` `sadikivnˈa`, before `sadikvna`).

## 2026-12-22: Wiktionary IPA with stress marks

The WikiPron files drop the stress marks, so stress was unmeasured until now. This set is the IPA of the Uzbek entries of en.wiktionary
(kaikki.org dump, CC BY-SA, evaluation only, not in the repository), split by sha256(word) % 5: bucket 0 is test, scored once on this date,
the rest is dev, which the rules were tuned on. Words: through `tools/collapse_uz.py`. Stress: position of the stressed vowel, words of two
or more syllables whose entry marks it. Where this section and the text above disagree, this section is the current state.

| set | system | words right | stress right |
|---|---|---|---|
| dev (387 words, stress on 241) | before | 92.5% | 92.9% |
| dev (387 words, stress on 241) | after | 92.5% | 95.0% |
| dev (387 words, stress on 241) | espeak-ng | 36.2% | 7.1% |
| test (100 words, stress on 62) | before | 91.0% | 93.5% |
| test (100 words, stress on 62) | after | 91.0% | 93.5% |
| test (100 words, stress on 62) | espeak-ng | 33.0% | 8.1% |

New: stress before the negative -ma (bormadi), the question particle -mi outside the stress, a short list of adverbs (bugun, ertaga). They come
from general knowledge of the language; the gold has almost no such words, so the change is unmeasured beyond "no loss".

## 2026-12-23

- `1995` is bir ming to‘qqiz yuz …, `1000` alone ming (spelling rules of 1995, rule 62). The letters ş ç ğ ö of the alphabet of 2026 read as sh ch g‘ o‘ (en.wikipedia.org Uzbek_alphabet).

## 2026-12-23

`baʼzan`, `hamisha`, `Kobil`, `Halima` are stressed on the syllable before the last (uz.wikipedia.org "Urgʻu").

## 2026-12-23: faults of the text pass

`5-chi` is beshinchi; dr. tel. h.k.
