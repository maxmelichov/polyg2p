# Urdu (`ur`)

The script leaves `ə ɪ ʊ` and doubling out, and `و ی ہ ا ن` stand for several sounds. A reading model (`ur.g2p`, 2.6 MB int8, in the
wheel; `src/reader.rs`) and a list of @LIST@ words with one reading (`ur-read.tsv`) write the sentence in a sounded spelling, and
`data/rules/ur.rules` reads that: phones, stress, numbers (lakh, crore), symbols. Marks the author wrote win over both.

Where the vowels come from: Hindi writes them. Urdu words were matched with the Hindi spelling of the same word (Wikidata lexemes, and by
consonant skeleton with 1.2 M Hindi word forms read by `src/hi.rs`), Persian loans with the readings of the Persian data, and @HAND@
frequent words were read by hand (`tools/ur_readings.txt`). The model learned from Hindi sentences rewritten in Urdu letters, which keep
apart what Urdu writes alike (میں mẽ / mɛ̃, اس ɪs / ʊs, کیا kjaː / kɪjaː), and from Urdu sentences labelled by the list.
Tools: `tools/ur_lexicon.py`, `tools/ur_rows.py`, `tools/train_reader.py`.

@TABLE@

- WikiPron `urd_arab_broad` (CC BY-SA) is used for evaluation only. The fold (`tools/collapse_ur.py`) is notation: `t͡ʃ`/`c`, `ɑː`/`aː`,
  `ɦ`/`h`, dental marks, length on nasal vowels. espeak-ng is scored with its own notation folded as well (`a` for ə, `ʂ` for s).
- The context score is on held-out Hindi sentences in Urdu letters, so it is a silver test.

Symbols as in Hindi: `c ɟ` for چ ج, `ʌ` for a stressed ə; long vowels always with `ː`.

Known gaps: words without a Hindi or Persian counterpart (place names, English loans, Arabic plurals), و as oː / uː / ɔː and ی as eː / iː
in rare words, the ezafe (وزیرِ اعظم) when it is not written, doubled consonants.
