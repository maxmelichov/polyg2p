# Danish (`da`): word-accuracy gate met on a fresh locked test

Lexicon first (`da.lex`: 198 982 words, built from the NST Danish pronunciation lexicon, CC0 per the Sprakbanken
record, SAMPA converted to IPA; stress before the vowel, stød `ˀ` after its carrier), then a char-level
transformer (`da.g2p`, 4 layers, d 256, ff 768, 6.4 M parameters, greedy decoding) for words outside it, then plain
letter rules without a pack. Both files live in the data pack, not in `src/`.

## Fresh locked test (second round)

The first-round model missed the word-accuracy gate on the held-out 10% (73.6% vs 75%). That held-out set had
picked its checkpoint, so it is now dev. A new test was cut from the training half: words with
`md5("da2|"+word)%10==0` (18 074 words), removed from the training data of the second-round model and locked
(sha256 in `tests/locked/MANIFEST.tsv`, one row in `LOOKS.tsv`). The second-round model was trained from scratch
on the remaining 160 973 words: 60 epochs, cosine decay, label smoothing 0.1, dropout 0.1, average of the last
5 epoch states, chosen between two sizes on dev only (small size 78.8%, this size 81.2% on the 19 935 dev words).

Model only (lexicon off), against the NST transcription, stress and stød marks inside the score, scored once:

| metric | limit | locked test (n 18 074) | dev (n 19 935) |
|---|---|---|---|
| word accuracy | 75% | **80.9% (met)** | 81.2% |
| PER (all marks) | 6.0% | 3.42% | 3.36% |
| segment PER (no stress, stød, length) | | 1.80% | 1.78% |
| stød F1 (position match) | 0.85 | 0.922 | 0.921 |

The shipped lexicon pack covers all NST words, so the test words are in the lexicon of the final pack; the numbers
above are for the model alone, which decides only words outside it. A rule-based compound splitter in front of the
model was tried in round one and lowered accuracy, so it is not in the lookup order.

## Running text

30 000 Tatoeba sentences, 192 452 tokens: lexicon hit rate 98.7% with the shipped pack, so the model decides
only 1.3% of tokens. 0 panics, 0 characters outside the vocabulary.
Expert passage (Wikipedia "Danish phonology", first sentence): not comparable, the published reading is an
indistinct, reduced one (`og` -> `ʌ`, `af` -> `æ`, syllabic consonants); collapsed PER 63%, listed as not met.
Function-word weak forms in running speech are not modelled.

Not done: weak-form table for function words.
