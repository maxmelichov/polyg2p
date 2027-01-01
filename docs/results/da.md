# Danish (`da`)

Lookup order for a word:

1. `da.lex` (in the wheel): 198,057 words converted from the NST Pronunciation Lexicon for Danish
   (Språkbanken, National Library of Norway, licence "CC Zero (public domain)") by `tools/da_build_lex.py`.
   SAMPA becomes the notation `sv.rs` and `de.rs` use: `ˈ`/`ˌ` right before the vowel, length `ː`, stød `ˀ`
   after its carrier, `ɐ̯` for the r-vowel after a vowel, `ʌ` for SAMPA `6` as a stressed nucleus, `ɕ` for `s'`,
   b d ɡ for the unaspirated stops. Abbreviation, acronym, multi-word rows and rows that carry an expansion
   (NST field 10: `hm` hektometer, `pt` platin) are skipped, and so are a word's rows that hold a multi-word
   reading (field 3 `New_Zealand`, `de_facto`), Roman numerals (`XI` elleve), a 2-3 letter token read as a longer
   word (`if` ifølge, `kgm`) and a lone letter read as a name (`j`, a surname; it is read as its letter name); a lower-case spelling beats a capitalised name; a
   closed-class reading wins (`i` ˈi rather than the letter name ˈiːˀ, `en` ˈen rather than the numeral ˈeːˀn,
   `af` ˈa, `man` mˈan), otherwise the most frequent transcription. Single words keep their stress mark.
   `da.lex` holds all of them (5.6 MB).
2. A listed word + `s` (genitive, Danmarks).
3. The model `da.g2p` (in the wheel, 1 MB), trained on the lexicon; see the next section. It answers only for words of up to 48 letters it knows, and its reading counts only if it
   has as many vowels as the spelling allows. A short word no Danish word is shaped like (adhd, dbu) is read by its letters instead. For a word it does not answer, and without the file: a
   listed word + a definite or plural ending (virusset), then 4 and 5.
4. A split into two or three listed words, with a linking `s` or `e` (the head keeps the primary stress);
   a derivational ending (lig, ning, eri, ring, hed, ...) is never a part.
5. Letter rules: stress on the first syllable, after be-/ge-/for-, or on a stressed loan ending (-tion, -ere,
   -eri, -itet, -at, -ør, ...); unstressed e is ə; postvocalic r is ɐ̯ / ɐ; soft d (ð) after a vowel, silent in
   -nd -ld -rd -dt -ds; soft g (-ig, -lig, sige, dag, jeg ɑj, bog ɔw); hv- hj- lose the h; p t k are b d ɡ
   outside the stressed onset; stød only where it is predictable (long vowel in a closed monosyllable, short
   vowel before sonorant + consonant); everything else from the lexicon.

## A model for the words the lexicon does not have (2027-01-01)

The decision trees of 2026-12-22 (next section) are replaced by a small transformer, 3 layers for the letters and 1 for the sounds (0.9 million weights, 8 bits each in the file).
It learned from the NST words and from 300,000 made-up words (two listed words joined, or a listed stem with another ending) read by a model six times as large that had learned
from the same list. `tools/train_lex_g2p.py` makes both.

**Strict split.** A random held-out word mostly has its stem or its other forms in the training list, which flatters the score. Here a tenth of the word families is held
out: no test word shares a stem or a compound member with a training word, nor its first 70% of letters. The model was chosen on 3,000 of the 7,370 words; the other 4,370 were
scored once with the recipe that ships (they had been part of one earlier score of the large model). The file in the wheel is trained by the same recipe on all words.

`tools/strict_split.py` makes the split and the scores. The trees were trained again without the held-out families, and the lexicon of both columns lacks them.

| 4,370 words, every mark compared | trees | model |
|---|---|---|
| right | 48.2% | **59.1%** |
| main stress in the right place | 81.0% | **87.5%** |
| right without stress marks | 52.8% | **62.6%** |
| right without stress and stød | 60.3% | **68.3%** |
| wrong sounds (PER) | 10.9% | **8.4%** |

Choices, on the 3,000 words, the model alone: the large teacher 54.9%; the small model without it 55.0%, with it **57.1%**; twice as wide 57.0%; syllables as output signs 53.8%, no faster.

**Order of the steps**, on 1,610 held-out words of a random split that have a listed stem: a listed word + *-s* is right in 90.4%, the model in 88.5%, so that rule stays before the model.
The other endings move the stød or change the vowel (*stilen* `sdˈiːˀlən`): stem + ending 54% to 62% for the common ones, the model 84% to 95%, so they come after it. A
split into two listed words is right in 41% to 49% where the model has 82% to 85%.

**A check, not a training source:** 20,000 words of udtaleordbog.dk (R. Schachtenhaufen, CC0 1.0) that NST lacks, in a coarse notation common to both: 74.3% with the trees, 79.9% with
the model. On shared words the two dictionaries agree in 87.8%. No model was trained on that dictionary. Fifteen readings listed by hand follow it (see
the end of the page); they are left out of this comparison, as are the nine words listed by hand for the real text below (none of the 24 was in the sample of 20,000, so no figure moved).

**Real text.** All words of 10,000 Tatoeba sentences and the 300 most used changed words of 9,684 news sentences (TV2 Nord, CC0) were read before and after, by what polyg2p says: 0.6% and 1.1% of the
running words change. What had got worse is corrected: *Google*, *iPhone*, *Facebook*, *covid*, *date*, *AaB* and a few more by hand, short forms without a period (*osv*, *iflg*, *pga*) read in
full, and the vowel count that drops garbled long words. Left: some foreign names and loans (*Edison*, *ciabatta*, *onlinebutikker*).

**Speed**, one core of a laptop that had other work to do, sentences per second, the first pass over the text (a word is read once and then remembered):

| | 9,683 Danish news sentences (19 words each) | 10,000 Danish Tatoeba sentences | 10,000 Swedish Tatoeba sentences (6 words each) |
|---|---|---|---|
| espeak-ng 1.52, its C library called directly | 3,200 | 11,900 | 98,000 |
| espeak-ng through Python (phonemizer) | 3,300 | | 58,000 |
| polyg2p before the model | 14,000 | | 126,000 |
| with the model alone | 5,200 | 34,000 | 39,000 |
| **with the model and its table, as shipped** | **7,700** | **52,000** | **59,000** |
| with a table twice as long | 8,800 | 60,000 | 67,000 |

The model takes about 0.5 ms for a new word, over three quarters of the whole time; over four fifths of that in matrix products. So `da-read.lex` and `sv-read.lex` (6 MB each) hold what it says for the
200,000 most frequent words that the lexicons lack, and only other words reach it. The table answers 41% of these words in the news text, 53% in Danish and 58% in Swedish Tatoeba; the
readings are the same with and without it (`tests/read_tables.rs`). Danish is faster than espeak-ng; **Swedish was faster and is now slower than its C library**, and as fast as espeak-ng through Python.
One news sentence is left out: espeak-ng crashes on it. Tried without a gain in speed: weights of 8 bits (a quarter of the size, equally right), fewer and longer output signs (less often
right), remembering 50,000 words in place of 20,000, sums eight at a time and fused multiply-add.

**The counts of words** come from NST N-gram, Språkbanken at the National Library of Norway: Danish News Text (https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-28/) and
Swedish (https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-11/). The field "Licence" of both pages: "CC Zero (public domain)".

## Letter-to-sound trees (2026-12-22)

Development sets; "before" is the same engine with the full `da.lex` and no trees. Scored with `tools/collapse_da.py`
(stress, stød, length dropped); "exact" keeps the primary stress, length and stød.

| set | n | before | after | espeak-ng 1.52 |
|---|---|---|---|---|
| WikiPron `dan_latn_narrow`, all | 7,139 | 67.9% (PER 7.7%) | **68.5%** (PER 7.3%) | 10.0% |
| WikiPron, frequency-weighted | | 89.0% (PER 7.1%) | 89.0% (PER 7.0%) | 47.2% |
| NST words left out of the lexicon (`--held 20`) | 9,790 | 63.7% (PER 7.0%) | **85.5%** (PER 2.4%) | 3.5% (PER 40.0%) |
| the same, exact | 9,790 | 38.3% | **72.7%** | |

Measured again on 2026-12-23 after the later changes: 71.2% (PER 6.8%), frequency-weighted 90.0% (PER 6.4%). The next section has the newest figures.

All 198,061 NST words were read with the old and the new files: one differs, `guðrún` (ð and ú are folded before the
lookup). In 4,000 Tatoeba sentences 275 word types read differently, nearly all
names, loans and compounds outside NST.

## Vowels next to r, soft g, unstressed o; the scoring fold (2026-12-23)

All figures here are development figures: words of WikiPron `dan_latn_narrow` with sha256 % 5 != 0. The errors of a third of them (1,900) were not read, but both parts were scored with every
candidate, so the second column is no blind test. "old fold" is
`tools/collapse_da.py` as it was, so its row shows the change of the readings alone; the new fold changes the measure, not the readings.

| fold | 3,811 words read while working, before / after | 1,900 words put aside, before / after |
|---|---|---|
| old, without the new lines | 70.8% / **78.2%** (PER 6.9 / 5.2) | 71.3% / **76.6%** (PER 6.5 / 5.3) |
| new | 78.3% / **87.0%** (PER 4.8 / 3.0) | 80.8% / **87.4%** (PER 4.3 / 2.9) |
| new, with ɶ / œ and ʌ / ɒ / ɔ kept apart | 75.4% / **84.7%** (PER 5.4 / 3.5) | 77.5% / **85.1%** (PER 5.0 / 3.3) |
| new, with a / æ / ɑ / ɐ kept apart too | 69.6% / **76.8%** (PER 6.9 / 5.2) | 70.9% / **76.9%** (PER 6.4 / 5.0) |

So of the 87.4% on the words put aside, 10.8 points come from the new lines of the fold, and the readings themselves gained 5.3 points in the old measure and 6.6 in the new one.
Frequency-weighted (new fold): 92.4% to 93.7% on the words read, 91.3% to 92.1% on those put aside.

espeak-ng 1.52 on the 5,711 words: 10.2% with the old fold, 11.8% with the new one.

What was wrong, by size, and what was done (`finish` in `src/da.rs`; words set right / made wrong on the 3,811 words that were read, then on the 1,900 that were not):

| cause | done | read | put aside |
|---|---|---|---|
| /ɛ/ before r written ɛ | `æ` in *værk*, *stjerne*, *jordbær*; a long one stays (*vejr*, *kær*, *kærlig*, *svært*) | +110 -6 | +38 -3 |
| /eː/ after r written eː | `ɛː` (*tre*, *grene*), `aː` for æ before soft d (*græde*) | +52 -1 | +27 -1 |
| /ø/ after r written ø | `œ` (*rød*, *tryk*) | +49 -1 | +18 -0 |
| unstressed o (and ov, oy) written ɐ, the symbol of -er | `ʌ` (*kontakt*, *frokost*, *virksomhed*, *orlov*) | +41 -0 | +28 -0 |
| ø after r written ʌ, the vowel of *tøj* | `ɶ` (*grøn*, *drøv*) | +25 -0 | +4 -0 |
| no j from soft g after a long vowel | `aːj ɛːj eːj` (*kage*, *læge*, *sag*), not in *dag* | +21 -1 | +13 -1 |
| `tj` | `tɕ` (*tjene*) | +10 -0 | +0 -1 |
| -rre with a long vowel; ɐ̯ before o; -eri with ə; -sinds-, *tusind* with e; be- inside a word with ə | short vowel + ɐ̯ (*herre*); `ʁ` (*erotik*); `ɐ` (*rytteri*); `ə`; `e` (*forberede*) | +21 -1 | +3 -0 |

Added after a review, almost unseen by the usual score because the fold joins ɶ = œ and ʌ = ɒ = ɔ (words won / lost with those kept apart, on the words read; put aside 83.8% to 85.1%):

* /œ/ before the r-vowel is `ɶ` (*gør*, *gøre*, *første*, *større*), row *gør* of the comparison table: +29 -18. The words lost are rows in the conventions that write œ there (Grønnum, Wikipedia).
* *ov* is `ɒw` (*over*, *skov*, *orlov*): +35 -1. The tables have no row for it and give `ʌ` for the vowel of *måtte*; the list has ɒ in 41 of the 46 words
  read where we had `ʌw`, and so has Wiktionary (*skov*, *dog*). *vogn* goes with them (Wiktionary `ˈʋɒwˀn`; the list has ɔ in its compounds). *vågen*, *vågne* have ɔː there, which NST
  shortens: left as `ʌw`.
* *og* inside a numeral has one form, the `ʌ` of the word (*fireogtyve* `fˈiːɐʌtˈyːvə`); NST has ʌw in most and ɐ in 22, 25, 75 and some ordinals.
* *lov*, *loven*, *lovene* and compounds are the law (`lˈɒw`, Wiktionary), not forms of *love*, to promise; *love* itself stays the verb, though it is also the plural of the noun.
  *vært*, the host, has the short vowel `æ`; the long one of the neuters in *-ært* comes with stød (*svært*).
* *end* is `ɛn` (it had the vowel of *en*) and *siger* `ˈsiːɐ` (Wiktionary), *bær* `bæɐ̯`, the noun, not the imperative `bɛɐ̯ˀ` of *bære* (Help:IPA/Danish; the list has it otherwise, one word lost).
* *er* is `æɐ̯`: Help:IPA/Danish writes it with the vowel of *bær*, which is `æ` in Basbøll and Den Danske Ordbog. The list writes `ɛɐ̯` and `ɛɒ̯̽` (the second in the narrow signs in which
  *bær* has ɛ), so the word now counts as wrong. It is one word, but 8% of the running words read: the frequency-weighted figure on them falls from 93.7% to 85.4%. The figures of the table
  above are without this change (with it 86.9% instead of 87.0% on the words read, the same on those put aside).
* Not changed: *her* `heɐ̯ˀ` (the list has e and ɛ), *den* and *om* without stød (the unstressed forms; no source opened gives them a stød).

Sources: the tables "Morphophoneme-phoneme-phone correspondence" and "Schwa-assimilation" of https://en.wikipedia.org/wiki/Danish_phonology (after Basbøll 2005 and
Grønnum 2005) and "Comparison of transcription schemes" of https://en.wikipedia.org/wiki/Help:IPA/Danish, which sets the symbols of Basbøll, Den Danske Ordbog, Grønnum and
others side by side. The vowels next to r have the values of Basbøll and Den Danske Ordbog; the symbols as a whole follow no single one of them (`tɕ` is Grønnum's, `ɐ` for -er is
Basbøll's where the dictionary has ʌ, `aː` is Molbæk Hansen's). ʌ and ɐ in unstressed syllables are two symbols more than two sounds: the article calls them usually merged. The dictionary's own site does not allow automated reading and was not opened.

The fold: the reference list mixes these conventions, sometimes within one word. One sound in two spellings by the tables: the marks on soft d, `tsʰ` for tˢ, `iːi` for iːə, `ɒ̯ ʌ̯` for the
r-vowel, `ɪ̯ ʊ̯` for j w, `ɒ̽` for ʌ, `ʁæ` (Grønnum) for `ʁɛ`, `r` and devoiced `χ` for ʁ, final `ʌ` for -er.

Lines that are a judgement, because the list's sign has more than one reading:

* A syllabic consonant is schwa + consonant or consonant + schwa. After another consonant it is read əC (*gammel*, *hesten*); -Ce words written so (*ende*, *hende*, *bange*, *penge*)
  are lost. `ll̩ ðð̩` are read lə, ðə (*lille*, *spidde*); *biddet*, *brødet* are lost. `ð̩ð̩` is -ede; *hovedet* is lost. After a vowel it is read lə, nə, ðə, mə (*side*, *time*): by the
  spelling that is an even guess, *nået*, *troet*, *pigen* are lost. These lines together are the largest part of the new measure: without them 82.2% instead of 87.4% on the words put aside.
* `m̩` after p b f v m and `ŋ̩` after k ɡ ŋ are ən (*hoppen*, *pakken*); *hjemme*, *penge* written so are lost.
* `ʊ` after a long vowel is read və (*leve*); it is also the wə of *tåge*, *borge*, which is lost.

Older joins that hide differences: ɐ = a (= æ = ɑ), so that -er equals -a (*tuber*, *tuba*); ɶ = œ; ʌ = ɒ = ɔ. The third and fourth rows above show what they are worth.

Not folded: `e` for ɛ in some rows (38 words), medial `ʌ` for -er- (about 15), ð / d in -et (13), ʋ / w between vowels (11).

Stød is not a large cause: in the words that agree otherwise it is the same in 96% (3,180 of 3,312, before the review). Stress is not marked in the list.

Also: *cd*, *wc*, *dvd*, *sms* are read letter by letter (they came out as `kd`, `vk`); *time*, *timer* are hours, not the English word (NST has the English reading first).

Left: English names and loans NST or the trees read as Danish (*tight*, *grape*), final `ɒ` of *lektor*, *censor* (`ɐ` in the list, eight words, no source),
the stød and secondary stress of *tidlige*, *nødvendige* (NST has them in all such adjectives, the list in none of eight), words where the list has a second everyday form (*blev* `blewˀ`, *meget*).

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

Not modelled: stød in derived and inflected words outside the
lexicon.

## 2026-12-23

* The short front vowels after *r* are lowered: /ɛ/ `a` (*ret* `ʁad`, *frem* `fʁamˀ`), /e/ `ɛ` (*ringer* `ʁɛŋɐ`); not before the r-vowel (extended the same day, see above). Wikipedia "Danish
  phonology" (after Grønnum 2005, Basbøll 2005); NST writes the vowel without it, so the "exact" figures against NST above are those of the version before.
* *og* `ʌ`, *også* `ˈʌsə`, the first forms of Wiktionary; NST has the full `ʌw`.
* *etc.* is *et cetera*; *NSA-manden* spells the acronym.
* WikiPron `dan_latn_narrow`, 5,711 words with sha256 % 5 != 0, `tools/collapse_da.py`: 853 right before, 882 after.

## More readings (2026-12-23)

- `USA` is said by letters (`ˌuˌɛsˈa`; Danish Wiktionary).

## Numerals of rulers and centuries

`Christian IV` and `Christian 4.` are den fjerde, `XIX århundrede` nittende (`src/rulers.rs`). Sources: https://lex.dk/punktum (Margrethe 2. is an ordinal),
https://da.wikipedia.org/wiki/Christian_4. ("Christian den Fjerde").

## 2026-12-23: faults of the text pass

frk. frøken; `3,50 kr.` with the coin apart. `kl` without its point is klokken before a number; `1/4 liter` is en kvart liter, `1/4 svarede` en fjerdedel.

## Small words (2026-12-25)

Articles, pronouns, prepositions, conjunctions and auxiliaries (`WEAK` in `src/da.rs`) have no stress, stød or length before another word of the phrase
(`jeg er i byen` jɑ æɐ̯ i …); alone and at the end of a phrase they keep them (`hvad ser du på?`). Before, every word had a full stress. In 250 sentences
63% of the words are now stressed, 67% in espeak-ng. Not done: stressed `den` and `det` (`den mand`), `en` as a number written as a word.

## 2026-12-25: frequent words

- `at` before an infinitive is `ʌ`; `podcast` has English sounds.

## Two schemes in one list: the comparison of 2027-01-01

WikiPron `dan_latn_narrow` mixes at least two ways of writing Danish, often in one word. In the narrower one `[e]` is the vowel of *læst*, which the other (and this package)
writes `ɛ`; `[ɛː]` is the vowel of *male*, here `aː`. The old score counts such pairs as errors. `tools/da_schemes.py` rewrites the list's transcription, never our reading, by
14 named mappings; a rewritten form is added and the old one stays. The old score stands beside the new one everywhere.

Development words (sha256 % 5 != 0). The 440 "hard" words are common words the old score or a model disputed, so the figure on them is no accuracy of Danish.

| | old | new |
|---|---|---|
| this package, all 5,711 words | 87.7% | **91.4%** |
| espeak-ng 1.52, all 5,711 words | 11.8% | 12.6% |
| this package, 440 hard words | 181 (41%) | **307 (70%)** |

"Table" is "Comparison of transcription schemes" in https://en.wikipedia.org/wiki/Help:IPA/Danish, "Phonology" is https://en.wikipedia.org/wiki/Danish_phonology.
The last column is how many of the 5,711 words only that mapping sets right.

| name | the list's sign = ours | reason | words |
|---|---|---|---|
| `e` | short `e` = `ɛ` | Table, row *læst*. Only in a closed syllable spelled æ, or spelled e when a transcription of the word shows signs of the narrow scheme; never before ð, nor in be-, ge- | 21 |
| `a` | `ɛː` = `aː` | Table, row *male*; only in words spelled with a | 11 |
| `ae` | `eː` = `ɛː` | Table, row *mæle*; only in words spelled with æ | 6 |
| `stop` | p t k without aspiration = b d ɡ | Table, rows *bål*, *dåse*, *gås*; Phonology: no contrast after s or at the end of a syllable | 31 |
| `flap` | `ɾ` = `d` | Phonology: /d/ between vowels | 3 |
| `syl` | syllabic ð l n m ŋ = ə and the consonant, in the order the spelling allows | Phonology, schwa assimilation | 41 |
| `er` | `ʌ`, `ɒ̽` = `ɐ` | Table, row *fatter*; only in words spelled with r | 28 |
| `aer` | `ɛ` = `æ` before the r-vowel | Table, row *bær* | 18 |
| `vw` | `w` = `v` after a long vowel or stød before schwa; `ʊ` = `və`, `ɡə` | Phonology; only in words spelled with v (g) | 17 |
| `glide` | final `ɪ`, `ʊ` = `j`, `w` | Table, rows *mig*, *hav* | 2 |
| `typo` | `ɘ ɭ ɳ ɱ` = `ə l n m` | signs no scheme of the table has; a judgement, no page backs it | 20 |
| `tj` | `tç`, `tˢj` = `tɕ` | Table, row *tjene* | 5 |
| `nk` | `n` = `ŋ` before k, ɡ | Phonology | 3 |
| `re` | `e` = `ɛ` after r | Table, row *brist* | 8 |

Control: one sound of a word that counts as right was changed on purpose; the share that still counts as right shows what the comparison cannot see.

| wrong on purpose | old | new | | wrong on purpose | old | new |
|---|---|---|---|---|---|---|
| ɛ for e | 1.8% | 2.9% | | w for v | 7.6% | 11.5% |
| e for ɛ | 1.8% | 5.2% | | v for w | 2.2% | 4.6% |
| eː for ɛː | 1.9% | 4.7% | | ðə for əð | 1.4% | **26.1%** |
| ɛː for eː | 1.3% | 3.8% | | ə left out | 0.9% | 4.2% |
| ɛː for aː | 2.4% | 6.4% | | p b, t d, k ɡ exchanged | 1.0% or less | 1.8% or less |
| ɔ for o | 2.1% | 2.1% | | ə for ɐ, ɐ for ə | 0.3% or less | 0.2% or less |

The order of ð and schwa is the one thing the new score hardly sees: `[ð̩]` in the list does not say it. Stress, stød and length are not compared, as before.

Fifteen common words NST reads otherwise are now as udtaleordbog.dk has them (R. Schachtenhaufen, CC0 1.0; the vowels in our signs): *vove, vover, vovede, vovet, voves* with a long
vowel, *slugt, slugte, slugten, saml, søndre, narko, snæver, snævert, bondegård, bryllup*. The same dictionary has *doktor*, *lektor* with a final ɒ, as NST; those stay.

## 2027-01-01: words, short forms and loans

- Checked frequent words after the NST lexicon (CC0); *-tor* as in *doktor*; loans.
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).
- The WikiPron fold counts several spellings of one Danish sound as different sounds, so a part of the misses is notation.

WikiPron, development words (5,711; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 87.1% | 87.7% |
| now | 87.5% | 87.9% |

**No source found** for these readings, which are listed by hand: *old*, *Homer*, *turde*, *gulve*, *aluminium*, *Per*, *traktor*, *mentor*. The published file of udtaleordbog.dk, about half of that
dictionary, has none of the eight (looked up 2027-01-01). It gives *lektor*, *faktor*, *motor* and *doktor* a final `ɒ`, as we read *traktor* and *mentor*.

### Where the licences are stated (read 2027-01-01)

* **udtaleordbog.dk**: the published file `udtaleordbog_dk.txt` of https://github.com/NewDanishPhonetics/Danish-pronunciation-dictionary-udtaleordbog.dk (sha256 fb209796...), one download;
  the pages of the site were not read word by word. The repository, "Dataset from udtaleordbog.dk", holds only the data, a README and its `LICENSE`, "CC0 1.0 Universal". The site's own
  page https://udtaleordbog.dk/download.php links to that repository and says "Dele af udtaleordbog.dk kan downloades og frit modificeres og benyttes til ethvert formål." (parts
  can be downloaded, freely modified and used for any purpose).
* **NST Danish and Swedish**: the field "Licence" of https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-26/ and
  https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-22/, the pages that offer the files: "CC Zero (public domain)".
* **News sentences** (reading and timing only, not in the repository): https://huggingface.co/datasets/alexandrainst/nordjylland-news-summarization, "The dataset is licensed under the CC0 license".
