# Marathi (`mr`)

Rules only (`src/mr.rs`; the Brahmic decoder `src/indic.rs` and the segment / stress code of `src/hi.rs`).
Notation is espeak-ng's, with no vowel length in the output (Marathi has none).

## Rules

* `ऐ औ` are `əi əu`, `ऋ` is `ɾu`; `ळ` is `ɭ`; `च ज झ` are `ts dz` (written `ʦ ʣ`) before a back vowel or a
  consonant and `c ɟ` before `i e`; `न्ह म्ह ल्ह` are aspirated sonorants (`आम्ही amʰi`).
* Schwa: the final one is dropped, except after a conjunct or `ं` + consonant (`अंग ʌŋɡə`, `अर्थ`); a
  medial one is dropped right to left in VC_CV (`गणपती ɡəɳʌpti`), never in the first syllable, never
  after a written conjunct, never before a conjunct.
* `ं` is homorganic before a stop, a nasalised vowel elsewhere. Stress as in `hi` (espeak's weight pattern).

## 2026-12-22: anusvara, -पणा

`ं` before `र व श ष स ह` is a nasal vowel with a `u` glide (`संस्कार sə̃uskaɾ`), before `य` with an `i` glide (`संयम sə̃ijəm`). The nouns in `-पणा` and
the words in `-पती` keep the schwa of the ending (`दमटपणा dəməʈpəɳa`, `गणपती ɡəɳpəti`; Wiktionary's list has `ɡəɳəpti`), and so do the adverbs in `-पणे` (`पूर्णपणे`), but not
the infinitives of short stems in `प` (`करपणे kəɾəpɳe`).

| set | before | after | espeak-ng |
|---|---|---|---|
| Wiktionary, all 4 268 (tuned on) | 95.0% | 95.8% | 69.1% |

`tools/collapse_mr.py` merges the two spellings of the glides; old and new numbers use it. No independent list with an open licence was found.

## 2026-12-23: endings with y, plural before a postposition

* The schwa before `-च्या`, `-ल्या` and the `-ण्या-` of the infinitive goes as before `-चा -ला -णे`: `आपल्या aplja`, `तुमच्या tumcja`, `करण्यासाठी kəɾɳjasaʈʰi`.
  The bare `-ण्या` and `-ण्यां-` of nouns keep it (`सारण्या`, `सारण्यांना`). Nouns whose own stem ends in `-ण्य -ल्य` keep it in every case form, like
  the bare word: `पुतण्या पुतण्याला putəɳjala`, `चांदण्यात`, `अरण्यात əɾəɳjat`, `अभयारण्यात`, `कौशल्याने kəuʃəljane`, `कैवल्य मांगल्य प्राबल्य दौर्बल्य वैफल्य अहल्या`
  (a list in `src/mr.rs`), and `कल्याण` in compounds (`लोककल्याण`). `लावण्यात` is read as the infinitive of `लावणे`.
* `न्ह म्ह ल्ह ऱ्ह व्ह` count as one consonant (`नव्हते nəʋʰte`, `तऱ्हेने təɾʰene`); `र्ह` of Sanskrit words is a cluster and keeps the schwa after it (`अर्हता əɾʰəta`).
* `च ज झ` are `c ɟ ɟʰ` before `य` (`त्यांच्या tjancja`, `राज्य ɾaɟjə`).
* The `ां` of the plural before an ending is `n`: `त्यांना tjanna`, `लोकांनी lokanni`, `वर्षांहून ʋəɾʂanhun`, `देशांमध्ये deʃanmədʰje`, also `-समोर -सोबत -शिवाय -सहित` and with `ही च`
  after the ending (`लोकांवरही lokanʋəɾhi`); inside words it is
  the nasal vowel with a glide as before (`मांस mãusə`).

Sources: "Marathi in Context" (University of Chicago, lib.uchicago.edu/e/su/southasia/marathi, read 2026-12-23), which writes `tumčya, kuṭhlya, ṭoplya, puṇyat`,
but `putəṇya, candəṇya`, `raǰyə, aǰya`, `tyanna, mulanna, səgyanni, bhosalyankəḍe`; en.wikipedia.org Marathi_phonology (the consonants before `-या` are one
palatalised consonant, `ʋʱ` is one phoneme); en.wiktionary.org declension tables (`bāṭalyānnā`). The same page of Wikipedia
lists `ɾʱ` among the consonants. Wiktionary list: 95.8% -> 95.9%; `बाटल्या` is read there with the schwa.

## Accuracy vs Wiktionary (WikiPron `mar_deva_broad.tsv`, 4 268 words after the letters-only filter)

Through `tools/collapse_mr.py` (merges `ts/tɕ`, `dz/dʑ`, `ɕ/ʃ`, vowel quality pairs, aspirate spelling).

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 95.9% | 0.8% |
| espeak-ng | 69.1% | 7.1% |

No frequency list exists for Marathi in wordfreq, so no frequency-weighted number. The two final-schwa
and after-cluster rules were chosen by measuring on this same gold (87.0 -> 90.4 -> 94.5), so the
number is optimistic; there is no held-out split.

Weak: the gold is inconsistent about medial schwa after the first syllable (`अडणे` keeps it, `कळणे`
drops it) and about `ts` vs `tɕ` (not scored: the collapse merges them); visarga is `h` where the gold
writes a breathy vowel.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py mr --all`).

Stress `ˈ` is written before the stressed vowel (espeak placement); a stressed schwa keeps its nasalisation.

## Numbers and symbols

`cardinal()` returns real number words (Indian system with Marathi's own 0-99 list, `शंभर` / `-शे` hundreds, `कोटी`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.

## 2026-12-23

- `1995पर्यंत`, `1995पासून`, `नंतर`, `पूर्वी` join the number like the other endings; `मधील` stays a word of its own (`5मधील` is पाच मधील).

## 2026-12-23: faults of the text pass

ज्ञ is dnj (ज्ञान); कि.ग्रॅ. किलोग्रॅम. A list of numbers with spaces stays apart (`7 12 100 205`); `2 500` is one number.
