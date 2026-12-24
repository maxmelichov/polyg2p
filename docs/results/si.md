# Sinhala (`si`)

A letter tagger, with rules as the fallback (`src/si.rs`; Sinhala's block layout differs from the other abugidas, so it has its own decoder).
Notation is espeak-ng's.

## Rules (fallback)

* The al-lakuna is written, so the inherent vowel is read wherever it shows: `ɐ` in the first syllable and `ə`
  after it (espeak's pattern). The `a` / `ə` choice is lexical in Sinhala and the gold mixes them, so the
  collapse merges `ɐ ə a` and it is not scored.
* Prenasalised letters `ඟ ඦ ඬ ඳ ඹ` are `ŋɡ ɲdʒ ɳɖ nd mb`; aspirates (`ඛ ඝ ඡ ඣ ඨ ඪ ථ ධ ඵ භ`) are the plain stops;
  `ෂ ශ` are `ʃ`; `ණ ළ` are read `n l` (the gold writes `n l`); a doubled consonant is long (`ස්ස sː`).
* Stress on the first syllable (espeak writes secondary stress too; not written here).

## 2026-12-22: letter tagger, number stems

Words are read by a letter tagger (`src/lettag.rs`): every letter picks a phone string out of the ones a dictionary shows for
it, by an averaged perceptron over the letters around it and the readings already chosen, with beam search. The model
(`data/si.ltag`, about 0.6 MB, compiled in) was trained by `src/bin/lettag_train.rs` on four fifths of the Sinhala pronunciation dictionary of
Google's language-resources (CC BY 4.0, see NOTICE; `tools/google_lex.py` converts it). The words are split by sha256(word) % 5:
bucket 0 is `test`: not trained on, scored once, never used for a rule or an error list (a few rows of the raw file were seen before the split was made). The rules below read only what holds a letter the model does not know.

Two habits of the source were taken out before training and scoring: a consonant doubled before another one, and word-final long vowels
written long or short at random (length follows the spelling; counted on the whole file, test words included).

| set | before | after | espeak-ng |
|---|---|---|---|
| Google dictionary, test (8 366 words, scored once) | 71.3% | 94.4% | 45.9% |
| Wiktionary broad, 378 | 88.1% | 88.1% | 82.0% |
| Wiktionary narrow, 621 | 85.8% | 85.7% | 83.4% |

The gain is mostly the choice of `ɐ` / `ə` (`අංකයක් ɐŋkəjɐk`, was `ɐŋkəjək`), which the Wiktionary score merges.
Numbers: what multiplies දහස, ලක්ෂ, කෝටි takes its stem form (`තුන්දහස්`, `එක් ලක්ෂ`, `හතළිස් පන් දහස්`), and a minus sign is read (`ඍණ`).
Google verbaliser cardinals, test: 50.0% -> 98.3% of 58. That data adds `-යි` to the digits of a decimal (`බින්දුවයි දශම පහ`); ours do not.

Weak: loans and names outside the dictionary.

## 2026-12-23: ණ and ළ, and a against ə

* Sinhala has one n and one l; the letters `ණ ළ` keep an old spelling (en.wikipedia.org/wiki/Sinhala_language: "lacking the retroflex nasal", no `ɭ` in the consonant table; the Google
  dictionary writes `n`, `l`. si.wikipedia.org/wiki/සිංහල_අක්ෂර_මාලාව has `ල්` alone among the laterals, but does list `ණ්`). Wiktionary writes `ɳ ɭ` after the letter in some entries and not in others
  (`ණ`: 7 to 6), so `tools/collapse_si.py` now takes them as `n l`, and `tʃtʃ` as `tʃː`. That is the whole gain below; no reading changed for it.
* The nasal before `ɖ` is written `ɳ` (`පඬු pɐɳɖu`, was `nɖ`), as in the table of that page. Before `ʈ` it stays `n` (`ඝණ්ටාව`): that table has no such cluster.
* `ɐ` against `ə` is not counted by the fold, because the broad list writes `a` everywhere in many entries. Counted apart on the narrow list, which keeps them apart: 91.6% of 586 places in the seen
  part, 92.1% of 266 in the unseen part; 83.1% and 83.1% of the words. Most of the rest are places where the reading follows the rule of the same page and the list does not: `ə` in the first
  syllable of 8 verbs of 28 (`කඩනවා kəɖənəʋaː`), where the page has it only in `කරනවා`, and before a last consonant (`ටිකක් ʈikək`), where it has `a`.

Two thirds of the development words were read, one third was kept aside; that third was scored with every candidate too, so all are development figures.

| Wiktionary, development part | read: before | after | kept aside: before | after |
|---|---|---|---|---|
| broad (204 + 103 words) | 89.7% | 93.6% | 83.5% | 91.3% |
| narrow (336 + 165 words) | 87.2% | 95.8% | 81.8% | 93.3% |

Left: `ශ ෂ` read `s` in most entries (9 of 10 in the narrow list): the page gives `ʃ` for learned words, "sometimes replaced by s", and `ʃ` in `ශ්‍රී`; kept. A last nasal is `ŋ` in native words by the same
page, `n` in the lists and in the dictionary (`දැන්`); kept.

## Accuracy vs Wiktionary (WikiPron `sin_sinh_broad.tsv`)

**Indicative only: the broad list has just 378 words after the letters-only filter (< 500).**
`tools/collapse_si.py` merges `ɐ ə a`, prenasalisation spellings, glide marks, `ɾ ɹ r`, gemination spelled
`ː` or doubled.

| set | word acc | PER |
|---|---|---|
| all 378 broad gold words, uniform | 88.1% | 2.5% |
| the 621-word narrow list, same collapse | 85.7% | not re-measured |
| espeak-ng, broad / narrow | 82.0% / 83.4% | 3.4% / 3.2% |

Rules tuned on these lists (the `ණ ළ` choice was set by measuring); no held-out split; espeak is close, so
the gap is small.

Weak: the `a` / `ə` split and the `u / o` pairs in the gold (`ඔද` is `uda`) are lexical; `ඥ`, `ඏ ඐ` and
other rare letters; the vowel `ඇ` vs `ඈ` length.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py si --all`).

`ˈ` is written before the first vowel (espeak placement).

## Numbers and symbols

`cardinal()` returns real number words (tens stem + unit (`විසි එක`), hundreds as one word (`දෙසිය`), `දහස`, `ලක්ෂ`, `කෝටි`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.

## 2026-12-23: faults of the text pass

Units (kg, km, °C) by the names and the order of the CLDR; the endings ක් කට කින් join a number.
