# Malayalam (`ml`)

Rules only (`src/ml.rs` on the shared Dravidian reader `src/dravid.rs`). Notation is espeak-ng's (`ɐ` inherent
vowel, `ɨ` for the closing chandrakkala, `c ɟ`, `ɾ r`, `ɻ ɭ ɳ`, `ʈ ɖ`).

## Rules

* The inherent vowel `ɐ` is always read; a word-final `്` is `ɨ` (`കടുപ്പ് kɐɖupːɨ`); chillu letters
  `ൺ ൻ ർ ൽ ൾ ൿ` are bare consonants.
* The stops `ക ച ട ത പ` voice between vowels (`അട്ടുക ɐʈːuɡɐ`, `ആചരിക്കുക`) and after the nasal of their place
  (`അങ്കം ɐŋɡɐm`, `അഞ്ച് ɐɲɟɨ`, `അണ്ടി ɐɳɖi`, `എന്ത് en̪dɨ`, `മുമ്പ് mumbɨ`, `സമ്പ്രദായം sɐmbɾɐdaːjɐm`; also after the
  anusvara, `കടുംകൈ kɐɖuŋɡai`), and stay voiceless word-initially, when doubled and in other clusters. See the last section.
* `ം` is homorganic before a stop and `m` finally; `ന` is dental `n̪` before a dental stop; `ഴ ɻ`, `ള ɭ`,
  `റ r`, `ര ɾ`, `ഫ f`; stress on the first syllable.

The two tables that follow were measured before the change of 2026-12-23 (last sections). The same list now gives 87.4% and 1.9% PER.

## 2026-12-22: palatal kk

The `ക്ക` of the verb endings `-ിക്കുക -ിക്കും -ിക്കുന്നു -യ്ക്കുക` is palatal, `kːj` (`ചിരിക്കുക ciɾikːjuɡɐ`): Wiktionary has it in 380 of its 416 words with `ിക്കു` and in all 49 with `യ്ക്കു`. The noun-initial `ക്ക` of `അടിക്കുറിപ്പ്` is not.

| set | before | after | espeak-ng |
|---|---|---|---|
| Wiktionary, all 9 455 (tuned on) | 91.0% | 94.6% | 60.1% |

## Accuracy vs Wiktionary (WikiPron `mal_mlym_broad.tsv`, 9 455 words after the letters-only filter)

`tools/collapse_ml.py` is the Telugu collapse (vowel-quality pairs including `ɨ/u`, glide marks, `ɾ/r`, palatal
affricates, gemination spelled `ː` or doubled); voicing and vowel length are not merged.

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 94.6% | 0.9% |
| espeak-ng | 60.1% | 6.9% |

No Malayalam frequency list in wordfreq (`--top` is empty), so no frequency-weighted number. Rules tuned on
this list; no held-out split.

Weak: the
voicing of a final `ത്/ട്` (`അത് adu` but `അതത് adatu`) is lexical; `ദ്ധ` / `ന്ത` details; the ZWNJ vowel
(`ഇദ്‌രീസ്`) is dropped by the decoder.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py ml --all`).

Changes: a legacy chillu (consonant + chandrakkala + ZWJ, `അവന്‍`) at word end is a bare consonant like `ൻ` and adds no closing vowel;
`ന്റ` is `ndr` (`എന്റെ`); `ˈ` is written before the first vowel.

`റ്റ` after a vowel is the geminate alveolar stop `tː` (`കാറ്റ് kaːtːɨ`, `പറ്റി pɐtːi`), not `rː`.

## Numbers and symbols

`cardinal()` returns real number words (compounding: tens + unit in one word (`ഇരുപത്തിയൊന്ന്`), hundreds with a stem (`നൂറ് / നൂറ്റി`), `ആയിരം`, `ലക്ഷം`, `കോടി`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.

## 2026-12-23: stops after a nasal are voiced

"All non-geminated voiceless stops and affricate become voiced intervocalically and after a nasal as in Tamil" (Wikipedia,
"Malayalam phonology", after Jiang 2010 and Krishnamurti 2003). The rules had the first half only, with `ണ്ട` as the one
nasal cluster; now `ങ്ക ഞ്ച ണ്ട ന്ത മ്പ` and `ം` + stop are all voiced. The aspirates keep their letter (`ഗ്രന്ഥം ɡɾɐn̪tʰɐm`), and so
does a stop after a chillu `ൻ` of another place (`വൻകുടൽ`), the `ക` of `ക്ഷ` (`ആകാംക്ഷ aːɡaːŋkʂɐ`: neither list has a word with a nasal before it) and a stop after
`എം`, the English name of the letter M (`എംപി empi`).

The two Wiktionary lists disagree here because they are two levels of the same entries: the broad one is phonemic and writes `ŋk mp ɲtʃ n̪t̪`,
the narrow one writes `ŋɡ mb ɲdʒ n̪d̪` in all of its words (`ങ്ക` 118, `ഞ്ച` 90, `ന്ത` 181, `മ്പ` 191). The reading follows the narrow one,
so the score on the broad list, used in the sections above, goes down without a word being read worse:

| list, `tools/collapse_ml.py` | before | after |
|---|---|---|
| WikiPron `mal_mlym_narrow.tsv` (1,234 words) | 33.8% | 79.7% |
| WikiPron `mal_mlym_broad.tsv` (9,477 words) | 93.3% | 87.3% |


## Endings after digits (2026-12-23)

An ending after a number joins the numeral, whose final ് gives way to a vowel: `7-മത്തെ` ഏഴാമത്തെ, `5-ാം` അഞ്ചാം, `15-ലെ` പതിനഞ്ചിലെ, `1767 ൽ` ...അറുപത്തിയേഴിൽ.
Ordinals: Unicode CLDR `common/rbnf/ml.xml`; case endings: en.wikipedia.org/wiki/Malayalam_grammar (അത്, അതിൽ).

## 2026-12-23: from Malayalam sources

* `ന` is dental at the start of a word, except before യ (`നമ്മൾ n̪ɐmːɐɭ`, `ന്യായം njaːjɐm`), and alveolar between vowels, at the end and before `റ`
  (ml.wikipedia.org/wiki/ന, after the encyclopaedia Sarvavijnanakosam and V. R. Prabodhachandran Nair; also Keralapanineeyam, chapter അക്ഷരമാല).
  The doubled `ന്ന` stands for both; it is dental here (193 of 218 entries of the list where the place is marked), alveolar in എന്നെ, നിന്നെ, ഉന്ന-, മിന്നൽ, മിന്നുക, കന്നി.
* `ത്` before a velar, a labial or a sibilant is `l` (`ഉത്സവം ulsɐʋɐm`): ml.wikipedia.org/wiki/ത, which gives the spellings ഉത്പത്തി - ഉൽപ്പത്തി, സത്കാരം - സൽക്കാരം.
* `ഃ` doubles the next consonant (`ദുഃഖം dukkʰɐm`, `അന്തഃപുരം`); it made the stop after it voiced before. All but two entries of the list have it so.
  ml.wikipedia.org/wiki/വിസർഗം says that the sound is not `h` there. `ൎ`, the older letter for `ർ`, was dropped (`പൎവ്വതം`).
* Stress: on the second syllable when the first has a short vowel and the second a long one (`കരാർ kɐɾˈaːr`), else on the first (`കാരം`):
  ml.wikipedia.org/wiki/മലയാളവർണ്ണവ്യവസ്ഥ after Mohanan. The page also cites a listening study (2011) that finds it always on the first.
* The voicing after a nasal (section above) is stated by the same page.

| list, `tools/collapse_ml.py` (folds the dental mark and stress) | before | after |
|---|---|---|
| narrow | 83.0% | 85.7% |
| broad (writes `t` in `ഉത്സവം`) | 87.4% | 87.1% |

## 2026-12-23: tap and trill, ല after a stop, ൃ

* `ര` is strengthened to the trill of `റ` before a consonant and at the end (`അവർ ɐʋɐr`), and stays `ɾ` before a vowel: Keralapanineeyam, chapter വർണ്ണവികാരങ്ങൾ
  (ml.wikisource.org). In a cluster it is `ɾ` with the soft letters and `r` with the others, and `ɾ` before `യ`: ml.wikipedia.org/wiki/മലയാളവർണ്ണവ്യവസ്ഥ, after Matthen 1969.
  The list agrees, except that it has `r` after `ബ` and `ഡ` (18 of 19 words) and `ജ` (`വജ്രം`, both words), `ɾ` after the aspirates `ഘ ഢ ധ ഭ` (`ഭ്രമം`, 11 of 11 words with `ഭ`), which the source does not name, and `r` before `ശ` (10 of 10); those follow
  the list. Before `യ` it is `ɾ` after a hard letter too (`സ്വാതന്ത്ര്യം sʋaːdɐn̪dɾjɐm`). `ഗ്രാമം ɡɾaːmɐm`, `പ്രിയം prijɐm`, `കാര്യം kaːɾjɐm`.
* `ൃ` is `rɨ` (`അമൃതം`; was `ɾu`): en.wikipedia.org/wiki/Malayalam_phonology; 62 of 76 words of the list.
* `ല` after a stop or `ഫ` is `ɭ` (`ക്ലാസ് kɭaːs`), after `ശ സ മ` it is `l`: 14 of 15 and 13 of 13 words of the seen part, no source found that states it.

The first two are not counted by `tools/collapse_ml.py`, which has one r and one close central vowel for `ɨ u`. Counted apart on the broad list, in words without `റ്റ ന്റ`: `r` against `ɾ` right in
67.1% before and 98.3% after (1 880 places, seen part), 66.9% and 98.7% (953, unseen part). The narrow list writes `ɲ` as `n̠ʲ`; the fold now reads that as `ɲ`
(notation only, the larger part of the gain on that list). Development part, two thirds read word by word, one third kept aside; that third was scored with every candidate too, so both columns are development figures:

| list | read: before | new fold | new rules | kept aside: before | new fold | new rules |
|---|---|---|---|---|---|---|
| `mal_mlym_narrow` (651 + 341 words) | 86.9% | 94.8% | 95.1% | 82.4% | 92.4% | 92.7% |
| `mal_mlym_broad` (5 039 + 2 559 words) | 87.4% | 87.4% | 87.6% | 87.0% | 87.0% | 87.6% |

The broad list is phonemic (`ŋk mp n̪t̪` for `ŋɡ mb n̪d̪`, `rr` for `റ്റ`): 451 of its 624 seen errors are only that. Left on the narrow list: an aspirate after a nasal, voiced there
(`സംഖ്യ sɐŋɡʱjɐ`), and `റ്റ` long after a consonant (`എസ്റ്റോണിയ`); the sources above have no such rule.
