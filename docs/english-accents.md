# English accents

Plain `en` is General American and is unchanged. Seven accent codes run the same engine (lexicon,
homographs, weak forms, numbers, word joining) and then rewrite each finished word (`src/en_accent.rs`).

| code | accent | built from | reference to score against |
|---|---|---|---|
| `en-gb` | Southern British (RP / SSBE) | rules + `data/en_gb_lex.tsv` (about 1,000 words from Britfone, MIT) + `data/en_brit_words.tsv` | WikiPron UK (below) |
| `en-au` | Australian | `en-gb` + rules | none with a usable licence: rule-derived |
| `en-nz` | New Zealand | `en-gb` + rules | none: rule-derived |
| `en-in` | Indian | `en-gb` + rules | none: rule-derived |
| `en-sc` | Scottish | American form + `data/en_brit_words.tsv` + rules | none: rule-derived |
| `en-ie` | Irish | American form + `data/en_brit_words.tsv` + rules | none: rule-derived |
| `en-ca` | Canadian | American form + rules | none: rule-derived |

Aliases: `en-uk`, `en_GB` and the like (case and `_` / `-` do not matter), `en-gb-scotland` for `en-sc`.
An unknown code such as `en-xx` is refused. South African English has no code: at this level of
transcription it has the phonemes of `en-gb`, so use `en-gb` for it.

The variants write which phoneme a word has, not fine vowel quality: Australian FACE is still `eɪ`.
A TTS model learns the quality from recordings of the accent; the phonemes tell it what cannot be heard
from a tag alone (r or no r, BATH, LOT, yod, mergers).

## What each one changes

- `en-gb`: no r unless a vowel follows, with linking r across words and inside hyphenated compounds
  (`fˈɑːɹ əwˈeɪ`, `fˈɑːɹ ˈɒf`, but `fˈɑː.` and `fˈɑː, əwˈeɪ`); LOT `ɒ`; CLOTH joins LOT (`dˈɒɡ`);
  GOAT `əʊ`; BATH `ɑː` (word list); NEAR `ɪə`, SQUARE `eə`, CURE `ʊə`; hurry / sorry / marry /
  squirrel keep short vowels while occurring, blurry, furry keep NURSE; moral, forest, quarrel,
  historic with `ɒ` but story, glorious, memorial with `ɔː`; `t` and `d` instead of the flap, and
  `tən` for the American glottal stop + syllabic n (kitten, written); yod after t d n (`njˈuː`,
  `djˈʊəɹɪŋ`); -ile, -ary / -ory, -ization endings; unstressed vowels written `ə` / `ɪ` (never
  `ɐ` / `ᵻ`).
  Weak forms of, was, from, been are `əv`, `wəz`, `fɹəm`, `biːn`; before a pause or at the end of
  the sentence they are strong (`wɒt ɪz ɪt mˈeɪd ɒv?`). A stranded preposition in the middle of a
  clause ("the man I heard of was there") is not detected and stays weak.
  Words the rules cannot reach from the American form (BATH words, tomato, laboratory) come from
  the word list; inflected forms of a listed word reuse it (passes, dancing, aunts). Words the
  engine reads by context (record, progress, produce, use) have each British reading in the list,
  and the one whose stress and final voicing match the engine's choice is taken. A few words come
  from the hand-written `data/en_brit_words.tsv` (schedule with `ʃ`, vase, yoghurt, lieutenant).
- `en-au`: TRAP before nasal clusters (dance, plants, branch, example) while grass, path, can't
  stay broad; unstressed `ɪ` before t d s z becomes `ə` (rabbit, wanted, roses); tune / dune /
  during with `ʧ` / `ʤ` (not across a word seam: courtyard); sure, poor, tour with `ɔː`, the
  vowel kept after `j`, `ʧ`, `ʤ` (pure, mature, endure).
- `en-nz`: as `en-au` but BATH stays broad everywhere, and SQUARE merges into NEAR (`skwˈɪə`).
- `en-in`: the `en-gb` phonemes with FACE `eː` and GOAT `oː`.
- `en-sc`: rhotic; LOT = THOUGHT `ɔ`; TRAP = PALM `a`; FOOT = GOOSE `u`; FACE `eː`, GOAT `oː`;
  no flap, `tən` in kitten; yod kept (new, during); wh as `ʍ` (which, somewhere); hurry `ʌ`,
  marry `a` against merry `ɛ`, squirrel `ɪ`; British word forms (herb with h, tomato, vase,
  schedule, lieutenant, -ile); fern `ɛɹ`, fir `ɪɹ`, fur `ʌɹ`; north and story with a short `ɔɹ`.
- `en-ie`: rhotic; FACE `eː`, GOAT `oː`; no flap, `tən` in kitten; yod kept; wh as `ʍ`; hurry,
  marry, squirrel and the British word forms as in `en-sc`.
- `en-ca`: American with THOUGHT merged into LOT / PALM (`kˈɑːt` for caught, `ɑːn` for on); sorry, tomorrow, borrow
  and sorrow with the vowel of story (`sˈɔːɹi`).

Not done: letter names (Z stays "zee"), British number wording ("one hundred and five"),
function words of `en-sc` / `en-ie` (was, what stay American), the length mark of `iː` in `en-sc` (Scottish vowel
length depends on the next sound), and a homograph whose British
reading the list does not hold (contrast) keeps the American reading run through the rules.

## The `en-gb` word list

`data/en_gb_lex.tsv` holds forms of Britfone where they differ from what the rules give and, if Wiktionary's UK list has the word, agree with it. Every form in the
list is Britfone's.

Provenance: Britfone is published under the MIT licence. Its author states that the transcriptions started from CMUdict, that published
dictionaries (Collins, Oxford, Cambridge, Macmillan) "were consulted rather than included", and
that the only sources included, "after heavy modification", were computer-readable ones "(like CMUDICT
and BNC)". polyg2p relies on that statement; it has not audited Britfone entry by
entry. The list is optional: with a header-only `data/en_gb_lex.tsv` the variant runs on its rules
and `data/en_brit_words.tsv`, at the "rules only" accuracy below.

## Accuracy of `en-gb`

Word accuracy against WikiPron's UK list (Wiktionary, CC BY-SA; not shipped; any listed variant counts; stress, length of unstressed
vowels and e/ɛ, a/æ spelling differences ignored). This is a count over
dictionary words, not the frequency-weighted top-20,000 figure the [table](built-in-languages.md#accuracy-and-speed) gives for other
languages.

| | words in the list (834) | other Britfone words (11,003) | words Britfone lacks (53,859) |
|---|---|---|---|
| plain `en` scored as British | 27.7% | 69.5% | 46.8% |
| `en-gb`, rules only | 37.8% | 92.5% | 62.5% |
| `en-gb` | 94.2% | 92.3% | 62.7% |

The first column is not an independent result for the full variant: those entries were kept
because this reference confirms them (or, for words it lacks, is not consulted). The other two columns are independent of the list. The
last one is mostly rare words and names, where the out-of-vocabulary model does the work (plain
`en` scores 68% on the same kind of list against American pronunciations).

Rules against Britfone itself: 90.5% of 15,147 words agree up to secondary stress and the
spelling of unstressed vowels.

Measured on 40,000 sentences with the command-line tool, an accent adds about 30-50% to the time of plain `en`.

## Tests

`cargo test --test en_accent` runs the rule tests and the sentence and word cases, with the English data of the Python package (or the folder in
`POLYG2P_DATA`).

