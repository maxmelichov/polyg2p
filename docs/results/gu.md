# Gujarati (`gu`)

Rules only (`src/gu.rs`; Brahmic decoder `src/indic.rs`, segment / stress code of `src/hi.rs`). Notation is espeak-ng's.

## Rules

* Inherent vowel `ə`; `આ` `a`; `ે ો` `eː oː`; `ઍ ઑ` `ɛ ɔ`; `ઐ ઔ` `əi əu`; `ું` is `ũ`.
* Schwa: final dropped (also after a conjunct, as the gold has it); medial dropped left to right in VC_CV,
  never in the first syllable, never straight after a dropped one.
* `ડ` is the flap `ɽ` unless word-initial, doubled or after a nasal; `ળ` `ɭ`; `ક્ષ` `kʂ`; `જ્ઞ` `ɡn`.
* `ં` is the homorganic nasal before a stop (`ɲ` before a palatal), a nasalised vowel elsewhere; geminate
  aspirates lose the aspiration on the first half.

## 2026-12-22: compounds, nasal vowels

The last element of a compound starts afresh (`નગર ખબર પતિ ગણિત વતી કથા સભા પણું પણી મરો જગત`: `ગાંધીનગર ɡandʰinəɡəɾ`), a final CəCV element keeps its schwa as in
Hindi but not the suffixes `-વું -ડું -ડો -ડી` (`કરડવું kəɾəɽʋũ`), and `ં` after a long vowel before a voiceless stop is a nasal vowel (`પાંચ pãc`) but for the learned
words in `-ાંત-` (`શાંતિ`).

| set | before | after | espeak-ng |
|---|---|---|---|
| Wiktionary, all 4 086 (tuned on) | 90.0% | 91.8% | 65.8% |

`tools/collapse_gu.py` writes the aspiration of a vowel as `h`; old and new numbers use it. No independent list with an open licence was found.

## 2026-12-23: postpositions after a cluster, ઍ and ૅ

* The postpositions written together with a word (`માં થી ને ના ની નું નો નાં`) do not bring back its last schwa: `ફિલ્ડમાં pʰilɖmã`, `વર્ષની ʋəɾʂni`, `વર્ગમાં`;
  after a cluster in a sonorant it stays, as in the word alone (`રાજ્યના ɾaɟjəna`). They also join a number in digits (`2010નો`).
  Source: en.wikipedia.org Gujarati_grammar, "Postpositions" (read 2026-12-23): words of their own that are only bound in spelling.
* `ઍ` and `ૅ` are `ɛ` (`ક્રૅશ kɾɛʃ`), only `ઑ ૉ` are `ɔ`; both were `ɔ` by mistake. Source: Gujarati_script (`æ`), Wiktionary (`બૅટ bɛʈ`, `ફ્લૅટ`).

Wiktionary list: 91.8% -> 91.9%.

## Accuracy vs Wiktionary (WikiPron `guj_gujr_broad.tsv`, 4 086 words after the letters-only filter)

`tools/collapse_gu.py` is the Hindi collapse (length, `ɑ/a`, `ʌ/ə`, `ɪ/i`, `ʊ/u`, `h/ɦ`, `c/tʃ`, `ɟ/dʒ`, r-sounds, aspirate
spelling `ʰ/ʱ`; keeps aspiration, nasal vowels, retroflexes).

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 91.8% | 1.6% |
| espeak-ng | 65.8% | 7.6% |

No Gujarati frequency list in wordfreq, so no frequency-weighted number. Rules tuned on this list (the
final-cluster and flap rules were chosen by measuring); no held-out split.

Weak: second-syllable schwa after an initial `અ` is lexical in the gold (`અટકવું` keeps it, `અખબાર` loses
it); consecutive deletions (`કરડવું`) are not modelled.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py gu --all`).

Stress `ˈ` is written before the stressed vowel (espeak placement); a stressed schwa keeps its nasalisation (`હંસ hˈʌ̃s`).

## Numbers and symbols

`cardinal()` returns real number words (Indian system with Gujarati's 0-99 list, `સો` hundreds, `કરોડ`, `અબજ`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.

## 2026-12-23: faults of the text pass

દા.ત. દાખલા તરીકે; a list of numbers with spaces stays apart (`7 12 100 205`); `2 500` is one number.
