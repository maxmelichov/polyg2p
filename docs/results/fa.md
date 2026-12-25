# Persian (`fa`)

Standard of Iran (Tehran). The script leaves `a e o`, doubling and the ezafe out, and `و ی ا ه` stand for several sounds. A reading
model (`fa.g2p`, 2.8 MB int8, in the wheel; `src/reader.rs`) writes the sentence in a sounded spelling, one letter for one sound, and
`data/rules/fa.rules` reads that: phones, stress, numbers, symbols. Marks the author wrote win over the model. Without the model file
the rules read the bare letters, which is not usable for speech.

Model: character transformer of two layers with tables of the neighbouring letters and of frequent words (`tools/distill_reader.py`), about 3,100 sentences a
second on one core of a Ryzen 7950X. The sentences scored below were kept apart (sha256 of the text).

Sentences (`tools/fa_eval.py --clean`, 2026-12-22). HomoRich has rearranged copies of its sentences and SentenceBench took sentences
from the same corpora, so the table has only sentences that share no run of six words with the training text (and are not in it):

| set | n | PER | words | homographs | espeak-ng `fa`: PER / words / homographs |
|---|---|---|---|---|---|
| **HomoRich, other sentences** (2026-12-24, one look) | 8 561 | **2.8%** | **88.9%** | **77.7%** of 5 367 | |
| HomoRich test, model until 2026-12-24 | 4 570 | **3.5%** | **86.4%** | **74.9%** of 2 665 | 7.0% / 74.4% / 45.9% |
| SentenceBench dev, model until 2026-12-24 | 180 | 5.3% | 81.3% | 60.2% of 161 | 7.3% / 75.2% / 44.7% |
| SentenceBench test, model until 2026-12-24 | 67 | **4.5%** | **82.8%** | 21 of 39 | 5.8% / 78.6% / 17 of 39 |

With the overlapping sentences: HomoRich test 5 000: 3.4% / 86.9% / 75.3%, SentenceBench test 83: 4.5% / 82.6% / 22 of 42 (model until 2026-12-24).

Words out of context (Tehran entries of WikiPron, `tools/collapse_fa.py`):

| set | n | word acc | PER | stress | espeak-ng: word acc / PER / stress |
|---|---|---|---|---|---|
| dev | 6 911 | 70.4% | 6.4% | 88.8% of 4 423 | 71.0% / 6.3% / 10.9% |
| test | 1 801 | 70.0% | 6.6% | 88.8% of 1 122 | **72.0%** / 6.1% / 12.1% |

With the list of words that stand alone (`fa-read.tsv`, 9,095 words the model misreads out of context, `tools/fa_read_words.py`, from the same CC0 data; 2026-12-23) the dev words are 74.6% / 5.5% / stress 90.5%, and with the rules of 2026-12-23 **76.9%** / 5.0%.
1.5 of these points come from the fold, which now takes the raised ʰ after a vowel as h and ɱ ɴ as n: with it the older rules have 76.1%. What each part gives: the rules alone, on bare letters, 18.5%; with the
model 72.5%; with the list too 76.9%. With the model of 2026-12-24 the dev words are **77.5%** (77.1% before, both counted by the same program). The rules add `a` in the patterns of `تشدد` and `متفکر`, one j in -iyat and -iye, a vowel before every doubled consonant, `aj uj` at the end of `جای بوی`, and
الله (`allɑh`, in names `-ollɑh`), which the model reads with the silent ه. They were written on two thirds of the dev words (75.7% to 76.7%, same fold); the third that was not looked at went from 76.8% to 77.5%.
Of 100 wrong dev words read by hand about 35 are right in another way (`نخود noxod / naxod`, `رژه`, `لاجوردی`, words with two readings).
The past of "to go" is raft- (رفتم raftam) in sentences too.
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
spelling.
