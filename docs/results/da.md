# Danish (`da`)

Lookup order for a word:

1. `da.lex` and `da.l2s` (in the wheel): 198,061 words converted from the NST Pronunciation Lexicon for Danish
   (Språkbanken, National Library of Norway, licence "CC Zero (public domain)") by `tools/da_build_lex.py`.
   SAMPA becomes the notation `sv.rs` and `de.rs` use: `ˈ`/`ˌ` right before the vowel, length `ː`, stød `ˀ`
   after its carrier, `ɐ̯` for the r-vowel after a vowel, `ʌ` for SAMPA `6` as a stressed nucleus, `ɕ` for `s'`,
   b d ɡ for the unaspirated stops. Abbreviation, acronym, multi-word rows and rows that carry an expansion
   (NST field 10: `hm` hektometer, `pt` platin) are skipped, and so are a word's rows that hold a multi-word
   reading (field 3 `New_Zealand`, `de_facto`), Roman numerals (`XI` elleve), a 2-3 letter token read as a longer
   word (`if` ifølge, `kgm`) and a lone letter read as a name (`j`, a surname; it is read as its letter name); a lower-case spelling beats a capitalised name; a
   closed-class reading wins (`i` ˈi rather than the letter name ˈiːˀ, `en` ˈen rather than the numeral ˈeːˀn,
   `af` ˈa, `man` mˈan), otherwise the most frequent transcription. Single words keep their stress mark.
   `da.l2s` holds letter-to-sound decision trees trained on these words (`src/l2s.rs`), `da.lex` only the 35,000 words
   the trees misread, so a listed word reads as before in 3.2 MB instead of 5.6 MB. The trees also read every word NST
   does not have, inflected forms and compounds included. Steps 2, 4 and 5 below apply only without `da.l2s`.
2. A listed word + `s` (genitive, Danmarks), or + a definite / plural ending (virusset).
3. An optional char model `da.g2p`, when a data directory has one (none ships).
4. A split into two or three listed words, with a linking `s` or `e` (the head keeps the primary stress);
   a derivational ending (lig, ning, eri, ring, hed, ...) is never a part.
5. Letter rules: stress on the first syllable, after be-/ge-/for-, or on a stressed loan ending (-tion, -ere,
   -eri, -itet, -at, -ør, ...); unstressed e is ə; postvocalic r is ɐ̯ / ɐ; soft d (ð) after a vowel, silent in
   -nd -ld -rd -dt -ds; soft g (-ig, -lig, sige, dag, jeg ɑj, bog ɔw); hv- hj- lose the h; p t k are b d ɡ
   outside the stressed onset; stød only where it is predictable (long vowel in a closed monosyllable, short
   vowel before sonorant + consonant); everything else from the lexicon.

## Letter-to-sound trees (2026-12-22)

Development sets; "before" is the same engine with the full `da.lex` and no trees. Scored with `tools/collapse_da.py`
(stress, stød, length dropped); "exact" keeps the primary stress, length and stød.

| set | n | before | after | espeak-ng 1.52 |
|---|---|---|---|---|
| WikiPron `dan_latn_narrow`, all | 7,139 | 67.9% (PER 7.7%) | **68.5%** (PER 7.3%) | 10.0% |
| WikiPron, frequency-weighted | | 89.0% (PER 7.1%) | 89.0% (PER 7.0%) | 47.2% |
| NST words left out of the lexicon (`--held 20`) | 9,790 | 63.7% (PER 7.0%) | **85.5%** (PER 2.4%) | 3.5% (PER 40.0%) |
| the same, exact | 9,790 | 38.3% | **72.7%** | |

Measured again on 2026-12-23 after the later changes: 71.2% (PER 6.8%), frequency-weighted 90.0% (PER 6.4%).

All 198,061 NST words were read with the old and the new files: one differs, `guðrún` (ð and ú are folded before the
lookup). In 4,000 Tatoeba sentences 275 word types read differently, nearly all
names, loans and compounds outside NST.

## Word accuracy (2026-12-15)

WikiPron `dan_latn_narrow` (CC BY-SA, evaluation only), the frequency-stratified 1,000-word sample (hermitdave
frequency list, 250 words per rank band), scored with `tools/collapse_da.py` (stress, stød, length dropped).
40 random gold items were read: 2 clear slips in non-first variants (`amerikaner`, `hoste`), 1 doubtful
(`jasmin` with ɕ); the reference is usable. "before" is the previous release (letters read one by one).

| | weighted | top 1k | rarer (1k+) | PER |
|---|---|---|---|---|
| before | 26.6% | 8.0% | 5.5% | 46.9% |
| letter rules only (no `da.lex`) | 54.9% | 58.4% | 46.0% | 16.0% |
| lexicon + rules (shipped) | **86.9%** | **74.4%** | **70.8%** | **6.9%** |
| espeak-ng 1.52 | 49.8% | 19.2% | 11.3% | 37.5% |

990 of the 1,000 words are in the lexicon (71.9% exact, PER 6.8%); the 10 that are not score 50.0% (PER 20.4%).
Most residual differences are notation: Wiktionary's narrow forms drop schwas into syllabic consonants
(`lille` l l̩, `igennem`), write r-vowels as ʌ/ɒ̽ and the short e/ɛ/æ split differently from NST.

## Words outside the lexicon

5% of NST (9,791 words, `md5("da-held|" + word) % 20 == 0`, `--held 20`) left out of the lexicon, then read
back. Exact match against NST with stress, stød and length, and collapsed as above:

| | exact, all marks | PER | exact, collapsed | PER collapsed |
|---|---|---|---|---|
| before | 0.2% | 58.0% | 2.4% | 46.2% |
| letter rules only | 8.6% | 32.3% | 30.9% | 15.8% |
| lexicon inflection / split + rules (shipped path) | **34.2%** | **16.3%** | **63.7%** | **7.0%** |

These are mostly long compounds and names; secondary stress inside a compound is the largest error class.

## Running text

30 sentences with times, dates, ordinals, amounts and abbreviations, plus every lexicon entry: 0 symbols outside
a 256-slot IPA inventory built on the Piper phoneme set (after NFD normalisation). The pass now reads `kr.`, `mio.`, `mia.`,
ordinals up to 100 (`24. december` fireogtyvende, `100. gang` hundrede), `d.` before a date as den,
`sek.`, `m.v.`, `pt.`/`p.t.`, and numeric dates with an ordinal day (`12.3.2021` tolvte marts).

Not modelled: weak forms of function words in running speech, stød in derived and inflected words outside the
lexicon.

## 2026-12-23

* The short front vowels after *r* are lowered: /ɛ/ `a` (*ret* `ʁad`, *frem* `fʁamˀ`), /e/ `ɛ` (*ringer* `ʁɛŋɐ`); not before the r-vowel. Wikipedia "Danish
  phonology" (after Grønnum 2005, Basbøll 2005); NST writes the vowel without it, so the "exact" figures against NST above are those of the version before.
* *og* `ʌ`, *også* `ˈʌsə`, the first forms of Wiktionary; NST has the full `ʌw`.
* *etc.* is *et cetera*; *NSA-manden* spells the acronym.
* WikiPron `dan_latn_narrow`, 5,711 words with sha256 % 5 != 0, `tools/collapse_da.py`: 853 right before, 882 after.

## More readings (2026-12-23)

- `USA` is said by letters (`ˌuˌɛsˈa`; Danish Wiktionary).

## Numerals of rulers and centuries

`Christian IV` and `Christian 4.` are den fjerde, `XIX århundrede` nittende (`src/rulers.rs`). Sources: https://lex.dk/punktum (Margrethe 2. is an ordinal),
https://da.wikipedia.org/wiki/Christian_4. ("Christian den Fjerde").
