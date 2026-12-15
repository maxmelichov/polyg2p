# Danish (`da`)

Lookup order for a word:

1. `da.lex` (in the wheel): 198,390 words converted from the NST Pronunciation Lexicon for Danish
   (Språkbanken, National Library of Norway, licence "CC Zero (public domain)") by `tools/da_build_lex.py`.
   SAMPA becomes the notation `sv.rs` and `de.rs` use: `ˈ`/`ˌ` right before the vowel, length `ː`, stød `ˀ`
   after its carrier, `ɐ̯` for the r-vowel after a vowel, `ʌ` for SAMPA `6` as a stressed nucleus, `ɕ` for `s'`,
   b d ɡ for the unaspirated stops. Abbreviation, acronym and multi-word rows are skipped; a lower-case
   spelling beats a capitalised name; the most frequent transcription wins, ties go to the function-word
   reading (`i`, `en`, `af` unstressed).
2. A listed word + `s` (genitive, Danmarks), or + a definite / plural ending (virusset).
3. An optional char model `da.g2p`, when a data directory has one (none ships).
4. A split into two or three listed words, with a linking `s` or `e` (the head keeps the primary stress).
5. Letter rules: stress on the first syllable, after be-/ge-/for-, or on a stressed loan ending (-tion, -ere,
   -eri, -itet, -at, -ør, ...); unstressed e is ə; postvocalic r is ɐ̯ / ɐ; soft d (ð) after a vowel, silent in
   -nd -ld -rd -dt -ds; soft g (-ig, -lig, sige, dag, jeg ɑj, bog ɔw); hv- hj- lose the h; p t k are b d ɡ
   outside the stressed onset; stød only where it is predictable (long vowel in a closed monosyllable, short
   vowel before sonorant + consonant); everything else from the lexicon.

## Word accuracy (2026-12-15)

WikiPron `dan_latn_narrow` (CC BY-SA, evaluation only), the frequency-stratified 1,000-word sample (hermitdave
frequency list, 250 words per rank band), scored with `tools/collapse_da.py` (stress, stød, length dropped).
40 random gold items were read: 2 clear slips in non-first variants (`amerikaner`, `hoste`), 1 doubtful
(`jasmin` with ɕ); the reference is usable. "before" is the previous release (letters read one by one).

| | weighted | top 1k | rarer (1k+) | PER |
|---|---|---|---|---|
| before | 26.6% | 8.0% | 5.5% | 46.9% |
| letter rules only (no `da.lex`) | 54.7% | 58.0% | 44.7% | 16.4% |
| lexicon + rules (shipped) | **86.9%** | **74.4%** | **70.8%** | **6.9%** |
| espeak-ng 1.52 | 49.8% | 19.2% | 11.3% | 37.5% |

990 of the 1,000 words are in the lexicon (71.9% exact, PER 6.8%); the 10 that are not score 50.0% (PER 20.4%).
Most residual differences are notation: Wiktionary's narrow forms drop schwas into syllabic consonants
(`lille` l l̩, `igennem`), write r-vowels as ʌ/ɒ̽ and the short e/ɛ/æ split differently from NST.

## Words outside the lexicon

5% of NST (9,808 words, `md5("da-held|" + word) % 20 == 0`, `--held 20`) left out of the lexicon, then read
back. Exact match against NST with stress, stød and length, and collapsed as above:

| | exact, all marks | PER | exact, collapsed | PER collapsed |
|---|---|---|---|---|
| before | 0.2% | 58.0% | 2.4% | 46.2% |
| letter rules only | 8.3% | 32.5% | 29.8% | 16.1% |
| lexicon inflection / split + rules (shipped path) | **33.5%** | **16.8%** | **63.1%** | **7.3%** |

These are mostly long compounds and names; secondary stress inside a compound is the largest error class.

## Running text

30 sentences with times, dates, ordinals, amounts and abbreviations, plus every lexicon entry: 0 symbols outside
a 256-slot IPA inventory built on the Piper phoneme set (after NFD normalisation). The pass now reads `kr.`, `mio.`, `mia.`,
ordinals up to 99 (`24. december` fireogtyvende) and numeric dates with an ordinal day (`12.3.2021`
tolvte marts).

Not modelled: weak forms of function words in running speech, stød in derived and inflected words outside the
lexicon.
