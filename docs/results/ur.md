# Urdu (`ur`)

The script leaves `ə ɪ ʊ` and doubling out, and `و ی ہ ا ن` stand for several sounds. A reading model (`ur.g2p`, 2.6 MB int8, in the
wheel; `src/reader.rs`) and a list of 29 000 words with one reading (`ur-read.tsv`) write the sentence in a sounded spelling, and
`data/rules/ur.rules` reads that: phones, stress, numbers (lakh, crore), symbols. Marks the author wrote win over both.

Where the vowels come from: Hindi writes them. Urdu words were matched with the Hindi spelling of the same word (Wikidata lexemes, and by
consonant skeleton with 1.2 M Hindi word forms read by `src/hi.rs`), Persian loans with the readings of the Persian data, and 1 300
frequent words were read by hand (`tools/ur_readings.txt`). The model learned from Hindi sentences rewritten in Urdu letters, which keep
apart what Urdu writes alike (میں mẽ / mɛ̃, اس ɪs / ʊs, کیا kjaː / kɪjaː), from Urdu sentences labelled by the list, and from templates with مَیں and میں together. Trainings: 40, 12 and 3 minutes.
Tools: `tools/ur_lexicon.py`, `tools/ur_rows.py`, `tools/train_reader.py`.

| WikiPron `urd_arab_broad` | n | word acc | PER | espeak-ng `ur` |
|---|---|---|---|---|
| dev, notation only (`broad`) | 5 040 | 11.6% | 33.4% | |
| dev, with `tools/collapse_ur.py` (2026-12-23) | 5 040 | 73.1% | 7.3% | 56.4% / 12.1% |
| test, notation only (2026-12-22, one look) | 1 256 | 11.0% | 33.1% | 4.1% / 47.2% |
| **test, with the fold** | 1 256 | **69.5%** | **8.0%** | 53.3% / 12.9% |

| words the sentence decides (میں اس ان کیا بنا دور ...), held-out sentences | n | right |
|---|---|---|
| model | 2 830 | 91.0% |
| the most frequent reading of each word | 2 830 | 83.9% |

- WikiPron `urd_arab_broad` (CC BY-SA) is used for evaluation only. The fold (`tools/collapse_ur.py`) is notation: `t͡ʃ`/`c`, `ɑː`/`aː`,
  `ɦ`/`h`, dental marks, length on nasal vowels. espeak-ng is scored with its own notation folded as well (`a` for ə, `ʂ` for s).
- The context score is on held-out Hindi sentences in Urdu letters, so it is a silver test (labels are the Hindi spelling; میں alone is 56% of it).

What each part gives on the same dev words: the rules alone, on bare letters, 24.8%; with the model 70.1%; with the model and the list 73.1%. With these two in place the rules decide little: they put back
what the spelling or the shape of an Arabic word shows and the reading misses, the `a` of -at before the endings (`قدرتوں qʊdɾətõ`), `a` in the pattern of `معاملہ مناسبت`, `ɪ` in `اعتراض` and in `قائد`,
two syllables in `معاف`, and the nasal vowel before a voiceless stop (`پانچ pãc`, but `چاند caːnd`; Masica 1991, p. 117, in Wikipedia "Hindustani phonology"). The patterns are in Wikipedia (ur) "اسم فاعل", "اسم مفعول".
The rules were written on two thirds of the dev words (71.5% before, 73.5% after); the third that was not looked at went from 70.8% to 72.3%. The test row is older than the rules.

Of 100 wrong dev words read by hand about 30 are right in another way: a word with two readings (`چھپنا` to hide, to be printed), or a variant of the same word (`قیادت qəjaːdət / qɪaːdət`, `اعتبار eːt- / ɪt-`).

Years are read in hundreds before a case word or `ء` (`1967 میں ʊnniːs sɔː sʌɽsəʈʰ`, `1978ء`). Since 2026-12-23 the list also has `ملک mʊlk`, `سو sɔː`, `دے deː`, and
corrected readings of `ملکی mʊlkiː`, `مؤثر mʊəssɪɾ` (en.wiktionary.org: mulk, sau, de, mulkī, mu'assir); `مؤلف`, `مؤرخ` follow the pattern of `مؤثر`.

Symbols as in Hindi: `c ɟ` for چ ج, `ʌ` for a stressed ə; long vowels always with `ː`.

Known gaps: words without a Hindi or Persian counterpart (place names, English loans, Arabic plurals), و as oː / uː / ɔː and ی as eː / iː
in rare words, a word with only some of its marks written (مُلک: the model fills the other letters without looking at the mark), the ezafe (وزیرِ اعظم) when it is not written, doubled consonants.

## 2026-12-23: faults of the text pass

The model may no longer write a silent ہ inside a word nor a long vowel for a plain ا at the start of one.
