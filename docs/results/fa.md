# Persian (`fa`)

Standard of Iran (Tehran). The script leaves `a e o`, doubling and the ezafe out, and `و ی ا ه` stand for several sounds. A reading
model (`fa.g2p`, 2.6 MB int8, in the wheel; `src/reader.rs`) writes the sentence in a sounded spelling, one letter for one sound, and
`data/rules/fa.rules` reads that: phones, stress, numbers, symbols. Marks the author wrote win over the model. Without the model file
the rules read the bare letters, which is not usable for speech.

Model: character transformer, 2.3 M parameters, trained 50 minutes by `tools/train_reader.py` on 474 000 sentences of
HomoRich-G2P-Persian (CC0) aligned letter by letter with their phonemes (`tools/fa_align.py`) and 46 000 isolated words from the same
rows. Every fifth sentence (sha256 of the text) was never trained on.

Sentences (`tools/fa_eval.py --clean`, 2026-12-22). HomoRich has rearranged copies of its sentences and SentenceBench took sentences
from the same corpora, so the table has only sentences that share no run of six words with the training text (and are not in it):

| set | n | PER | words | homographs | espeak-ng `fa`: PER / words / homographs |
|---|---|---|---|---|---|
| **HomoRich test** | 4 570 | **3.5%** | **86.4%** | **74.9%** of 2 665 | 7.0% / 74.4% / 45.9% |
| SentenceBench dev | 180 | 5.3% | 81.3% | 60.2% of 161 | 7.3% / 75.2% / 44.7% |
| **SentenceBench test** | 67 | **4.5%** | **82.8%** | 21 of 39 | 5.8% / 78.6% / 17 of 39 |

With the overlapping sentences: HomoRich test 5 000: 3.4% / 86.9% / 75.3%, SentenceBench test 83: 4.5% / 82.6% / 22 of 42.

Words out of context (Tehran entries of WikiPron, `tools/collapse_fa.py`):

| set | n | word acc | PER | stress | espeak-ng: word acc / PER / stress |
|---|---|---|---|---|---|
| dev | 6 911 | 70.4% | 6.4% | 88.8% of 4 423 | 71.0% / 6.3% / 10.9% |
| test | 1 801 | 70.0% | 6.6% | 88.8% of 1 122 | **72.0%** / 6.1% / 12.1% |

With the list of words that stand alone (`fa-read.tsv`, 9,615 words the model misreads out of context, `tools/fa_read_words.py`, from the same CC0 data; 2026-12-23) the dev words are **74.6%** / 5.5% / stress 90.5%.
The past of "to go" is raft- (رفتم raftam) in sentences too: the data write about half of رفتم, رفتیم, رفتید with o (roft-, "swept"), and the model learned both.
مرداد, the month, is now mordād and not mardād also in a date in digits (Wikipedia "Mordad"). The test words were not scored again: the test row is without the list.

Without it espeak-ng is a little better on single dictionary words; the model is better on running text, where the ezafe and the homographs count.
The stress row counts misread words too; on the dev words with the right phones 97% are right. In 68 of the 913 dev homographs the marked
reading is not in the gold sentence itself, so 100% cannot be reached.

- PER is over the letters of the phoneme strings without spaces, stress and glottal stops, `ow` = `o`; homographs are
  counted when the reading of the marked word is in the output.
- SentenceBench (github.com/MahtaFetrat, GPL) and the Tehran entries of WikiPron's `fas_arab_narrow` (CC BY-SA, filtered by
  `tools/collapse_fa.py`) are used for evaluation only. The classical `fas_arab_broad` list is another standard and is not scored.
- The first 1 500 held-out HomoRich sentences were read while tuning, so they count as dev; the test sentences are other ones.

Symbols: `ɑ a e o i u`, `ɢ` for ق and غ (one sound in Tehran), `ow` as `o` like espeak-ng.

Windows: the model reads worse far into a window. A word after 75 characters was read as
at the start of the window in 73% of the cases, after 90 in 47%, after 105 in 19%, with its vowels lost (`می‌کنند` miknnd). The model now
reads at most 80 characters at a time, cut at a comma or a space.

Dates in Persian digits are read (`۱۲/۵/۲۰۲۰`); a Persian year has the months of the Persian calendar (`۱۳۹۹/۰۵/۱۲` 12 mordād).

Known gaps: the ezafe before an adjective that could also be a predicate, rare words and names, verbs with a detached prefix, colloquial
spelling. About half of the training sentences are machine-written (GPT-4o, by the dataset's own account), with the vowels of its authors.
