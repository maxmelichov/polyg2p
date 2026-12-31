# Hindi (`hi`)

Rules only (`src/hi.rs` on the shared Brahmic decoder `src/indic.rs`; no lexicon, no model). Notation is
espeak-ng's: `c ɟ cʰ ɟʰ` for the palatal stops, `ʰ` for every aspirate, `ɾ ʋ ɽ`, `ʌ` for a stressed
schwa, nasalised vowels as vowel + U+0303.

## Rules

* Schwa deletion: word-final schwa dropped (kept after a final cluster ending in `y`, in `r` unless
  the first member is `r`, in `ñ`, in `-tva / -śva`, and in `ṣ/ś/n + nasal`; kept in `-iya`); medial
  schwa dropped left to right in VC_CV (one consonant, then a pronounced vowel), never in the first
  syllable, never before a conjunct, never straight after a written conjunct (`धन्यवाद dʰənjəʋaːd`), never straight after a deleted schwa (`लोकसभा loksəbʰa`), never before *-ति* (`प्रगति pɾəɡətɪ`, `राष्ट्रपति`); always before an independent अ or आ (`दरअसल dəɾəsəl`, `मेकअप`).
  The final-cluster table was read off the Wiktionary gold (e.g. `त्र` 121 keep / 4 drop, `स्त` 0 / 44).
* `ं` before a stop is the homorganic nasal (palatal series and sibilants take dental `n`, `व` takes
  `m`, as the gold does); otherwise, and for `ँ`, the vowel is nasalised. Final `-əṃ` is `-əm`.
* Nukta letters `क़ ख़ ग़ ज़ फ़ ड़ ढ़` = `q x ɣ z f ɽ ɽʰ`; `ज्ञ` = `ɡj`; geminate aspirates lose the aspiration
  on the first half (`अच्छा ʌtcʰaː`).
* Stress mark `ˈ` sits right before the stressed vowel, after the onset, as espeak writes it (`भारत bʰˈaːɾət`); a stressed schwa is `ʌ` and keeps its nasalisation (`हँसना hˈʌ̃snaː`). Stress follows espeak's weight pattern (final CVːC / CVCC, else last heavy non-final syllable, else first).
  Secondary stress is not written.

## 2026-12-22: compounds, two-beat stems, nasal signs

* The last element of a compound starts afresh when it is one of `करण जनक नगर पन हीन भूमि पात वचन क्रम पहिया` (`भावनगर`, `आधुनिकीकरण`).
* A rhyming stem is two beats (`गड़बड़ाना ɡəɽbəɽaːnaː`, `अचकचाहट`); without the rhyme it is stem + suffix (`पकड़वाना pəkəɽʋaːnaː`, `समझदार`).
* `ँ` before a voiced stop is a nasal consonant (`आँगन aːŋɡən`), else a nasal vowel; `ं` after `ई ए ऐ ओ औ` before a voiceless consonant is a nasal
  vowel (`खींचना`), except in the loans in `-ेंट -ेंस -ैंक -ैंट -ैंप`; before `व` after a long vowel also (`गांव`).
* The final schwa stays after a cluster that rises in sonority (`विघ्न`, `राजस्व`, `चिह्न`, `अम्ल`) and goes after `न्न` (`प्रसन्न`).

| set | before | after | espeak-ng |
|---|---|---|---|
| Wiktionary, all 30 377 (tuned on) | 92.4% | 96.1% | 73.6% |
| schwa slots of a dictionary list, test (4 970 words, scored once), all / medial | 95.8% / 96.1% | 96.6% / 97.1% | not measured |

The dictionary list is the data of Arora et al. 2020 (github.com/aryamanarora/schwa-deletion), scraped from printed dictionaries: evaluation only.
Only which inherent vowels are pronounced is scored; words whose transcription does not line up with the spelling (23% of dev) are left out.
Dev: 95.5% / 95.9% -> 96.6% / 97.0%. `tools/collapse_hi.py` now writes the aspiration of a vowel as `h`; old and new numbers use it.

Weak: `-ों -ो` plurals whose stem keeps its schwa, three-schwa runs in unknown compounds, names and loans.

## Accuracy vs Wiktionary (WikiPron `hin_deva_broad.tsv`)

Through `tools/collapse_hi.py` (merges vowel length, `ɑ/a`, `ʌ/ə`, `ɪ/i`, `ʊ/u`, `h/ɦ`, `c/tʃ`, `ɟ/dʒ`,
r-sounds, aspirate spelling and dental marks; keeps aspiration, nasal vowels, retroflexes, nukta).

| set | word acc | PER |
|---|---|---|
| top 11 385 frequent gold words (wordfreq-weighted) | 99.4% | 0.7% |
| all 30 377 gold words, uniform (2026-12-23) | 96.3% | 0.7% |
| espeak-ng, frequent / all | 93.3% / 73.6% | 4.2% / 5.2% |

The final-cluster rule and the anusvara places were tuned on this same gold, so the numbers are
optimistic; there is no held-out split. Stress is not in the gold and is unscored.

Weak: the gold has real disagreement in medial schwa (`समझने` keeps the `ma` schwa, `लोकसभा` the `sa`
schwa: a left-to-right and a right-to-left word in one list); morphological suffix boundaries are not
modelled; `ऐ` is `ɛː` where some Wiktionary entries write `əi`.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py hi --all`).

The collapse no longer merges the nukta flaps `ɽ ɽʰ` into `ɾ` (the docstring said they stayed distinct); this lowers the espeak row, which writes `ɾ` there, and leaves ours unchanged.

## Numbers and symbols

`cardinal()` returns real number words (Indian system: lakh, crore, arab, kharab; full 0-99 list, `सौ` hundreds); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.

## 2026-12-23

- `1995में` is said like `1995 में`: the case word stays a word of its own and the year is said in hundreds (Punjabi `1995ਵਿੱਚ` too).
- `ऐ` before `य` is `əi` and `औ` before `व` is `əu` (`भैया bʰəijaː`, `तैयार təijaːɾ`, `कौवा kəuʋaː`); elsewhere they stay `ɛː ɔː` (`है`, `और`).
  79, 87, 88 are `उनासी सतासी अठासी`. Both as in the standard of the Central Hindi Directorate, "देवनागरी लिपि एवं हिंदी वर्तनी का मानकीकरण", 3.11.1 and 4.1
  (chd.education.gov.in, in Hindi, read 2026-12-23). Wiktionary, development part, `tools/eval_rules.py`: 81.8% -> 81.9% of words, phone errors 3.2% both times.

## 2026-12-23: faults of the text pass

कि.ग्रा. किलोग्राम; a list with spaces stays apart (`7 12 100 205`), a number with spaces between its groups is one (`2 500`, `1 000 2 000`, `2 000-3 000`).

## Small words (2026-12-25)

Postpositions, particles, `और`, `कि` and the forms of `होना` in `WEAK` (`src/hi.rs`) have no stress inside a phrase; alone they keep it. 72% of the words of
250 sentences are stressed, 73% in espeak-ng, 100% before.

## 2026-12-25: frequent words

- The dot that print leaves out is put back before reading: फ is `f` but in native stems (फिर, फल, फूल, गुफा keep `pʰ`), and about 130 loan stems have `z` for ज (हजार, चीज, जरूरत).
- The inherent vowel is `ɛ` next to an h that closes its syllable or stands before another inherent vowel (पहला `pˈɛhlaː`, शहर `ʃˈɛhɛɾ`); espeak-ng keeps `ʌ ə`. यह is `jˈeː`.
- सिंह at the end of a name is `sˈɪŋɡʰ`; the visarga of दुःख is silent; *-चारी* is a word of its own (कर्मचारी `kəɾmcˈaːɾi`).

## 2027-01-01: words, short forms and loans

- *संगठन*, *संकलन*, *श्रीनगर* keep the schwa inside (2027-01-01).

WikiPron, development words (24,381; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 94.3% | 98.4% |
| now | 94.3% | 98.4% |
