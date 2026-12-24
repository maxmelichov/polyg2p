# Norwegian Bokmål (`nb`, also `no`, `nob`, `nor`)

East Norwegian as read from a manuscript. Lookup order for a word (`src/nb.rs`):

1. `nb.lex` + `nb.l2s` (in the wheel, 4.0 MB), made by `tools/nb_build_lex.py` from NB Uttale
   (https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-79/, East Norwegian, "written" style), with the rows
   chosen by the NST Bokmål lexicon (https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-23/), both "CC Zero
   (public domain)". `nb.l2s` holds letter-to-sound decision trees (`src/l2s.rs`) trained on 653,498 words, `nb.lex` the
   56,000 of them the trees misread. The trees also read the words the lexicon does not have.
2. Without the files, short letter rules.

A definite noun in -et has a silent t, a participle does not: `landet` is `lˈɑnə`, after har / hadde / ble / blir ... `lˈɑnət`
(740 listed pairs). Function words carry no stress (own list).

Notation as in `sv` and `da`: `ˈ`/`ˌ` right before the vowel, `ː` on vowels only, the two tone accents not marked; kj `ç`, sj skj `ʃ`,
r + dental `ʈ ɖ ɳ ɭ ʂ`, ei au øy `æɪ æʉ œy`.

Text: `kl. 14.30`, `17. mai 1994`, `3.4.2024`, `kr 49,90`, `50 %`, `-5 °C`, `80 km/t`, `1 250`, years 1100-1999 by hundreds, ordinals to 100,
50 abbreviations (`f.eks.`, `bl.a.`, `dvs.`, `pga.` ...).

## Word accuracy (2026-12-22)

WikiPron `nob_latn_broad` + `nob_latn_narrow` + `nor_latn_broad` (CC BY-SA, scoring only), one word list, split by
sha256(word) % 5; bucket 0 is the test and was scored once. `tools/collapse_nb.py` folds length, tone, stress,
retroflexes and r variants. The list is mostly rare words (its frequent part is small), so it says little about
everyday text.

| set | n | polyg2p | espeak-ng 1.52 `nb` |
|---|---|---|---|
| WikiPron dev | 3,250 | 83.5% (PER 3.1%) | 47.1% (PER 11.8%) |
| WikiPron test | 804 | **86.8%** (PER 2.5%) | 49.1% (PER 11.6%) |

Words left out of the training (NB Uttale, whole lemmas, `--held 20 --salt "nb-test|"`), scored once; the trees here were trained without
them. They come from the same dictionary as the training words, so they measure unseen words, not agreement with an independent source.

| set | n | polyg2p | espeak-ng 1.52 `nb` |
|---|---|---|---|
| left-out words, a quarter of the split | 8,300 | **91.0%** (PER 1.1%) | 40.8% (PER 8.9%) |
| the same, with primary stress and length | 8,300 | 78.8% | not comparable (other notation) |

There is no "before": the language is new. Without the files the letter rules read, not measured.

## Gaps

* Loans and names the lexicon does not have (`abandon` `-ɔŋ` read `-uːn`, `abattoir`); English spellings.
* Compounds of a rare first member may stress the wrong part (`abborbråte`).
* The article and the numeral `en` are one unstressed reading.
* Nynorsk is not covered.

## 2026-12-23

*etc.* is *et cetera* (was read as a word `ɛtk`); *NSA-mannen* spells the acronym.

## More readings (2026-12-23)

- `New York`, `New Zealand` begin with `njˈʉː` (Store norske leksikon, New York).

## Numerals of rulers and centuries

`Harald V` and `Harald 5.` are den femte, `XX århundre` tjuende (`src/rulers.rs`). Source: https://snl.no/regentnummer.

## Scoring fold (2026-12-23)

`tools/collapse_nb.py` took the tone accents away only as separate marks, so entries that write them on one code point (`bûkːə`, `lɛ̂ɡə`) could never be right,
and it gave each letter of a retroflex cluster an r of its own (`først` `fœʂʈ` became *rst + rt*). Both are notation. No rule was changed.

| WikiPron `nob_latn_broad`, dev | words | before | after |
|---|---|---|---|
| looked at | 1,470 | 82.7% | 84.9% |
| kept aside | 703 | 84.5% | 86.5% |

Of the 222 words still wrong in the first part 76 are forms of eleven rare stems (`abild-` 18, `abandon-` 11, `abbor-`, `bæsj-`, `tæsj-` 7 each, `abgeschmackt-` 6 ...).
Unstressed o before the stress was tested as `ɔ`: 75 words lost for 21 won.

## 2026-12-23: faults of the text pass

A price with two decimals is said with the coin apart (kr 49,90). `kl` without its point is klokka before a number; `3/4 time` is trekvart time, `1/4 svarte` en firedel.
