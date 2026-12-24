# Burmese (`my`)

Rust module `src/my.rs`: spoken standard Burmese. Syllables by script rules, words by the list `data/my_words.txt`, reduced
first syllables, voicing inside a word and in compounds, a table of 140 words that are not read as written, both digit
sets, numbers, and Zawgyi text (recognized and converted).

Notation: tones as Chao letters after the syllable: low ˨, high ˥, creaky ˥˧ with a creaky vowel (a̰); a syllable closed by ʔ
and a reduced one (ə) have none; final nasal ɴ.

## Accuracy

| set | n | polyg2p acc / PER | espeak-ng `my` acc / PER |
|---|---|---|---|
| WikiPron `mya_mymr_broad`, dev | 6 340 | 74.9% / 5.2% | 0.0% / 78.5% |
| WikiPron `mya_mymr_broad`, test | 1 607 | 73.2% / 5.4% | 0.0% / 79.1% |
| myG2P 2.0, dev | 19 181 | 66.2% / 5.9% | 0.0% / 80.9% |
| myG2P 2.0, test | 4 823 | 65.6% / 6.1% | 0.0% / 81.1% |

`tools/collapse_my.py` turns the accents of the gold into tone letters, one to one, and joins ə and a̰ in syllables that are not
the last. Without that conversion the notations cannot be compared, so the broad score of `eval_rules.py` (6.9% / 60.1% on
WikiPron dev) says nothing about the reading. With the conversion alone, without ə = a̰, an earlier build of the same day had
71.4% / 7.3% on WikiPron dev. The test splits were scored once.

myG2P (CC BY-NC-SA 4.0) and myPOS (CC BY-NC-SA) were used for evaluation only; nothing of them is in the package. In the copy
of myG2P that was scored, the Greek letter ὲ was put right to ɛ̀, and ɬ to l̥.

Word segmentation against myPOS 3.0 (first 8 000 sentences): boundary precision 0.880, recall 0.904, F1 0.892.

## Data and licence

`data/my_words.txt`: 39 111 words, 1.09 MB (0.18 MB gzipped), from ICU's `burmesedict.txt` (Myanmar Karen Word Lists, BSD-style
licence, text in NOTICE), built by `tools/my_words.py`.

## Text

`၏` ʔḭ˥˧, `၍` jwḛ˥˧, `၌` n̥aɪʔ and `၎င်း` ləɡaʊɴ˥ are words written with signs that Unicode counts as punctuation; they are read, after a Latin word too (`Google၏`; readings of the
English Wiktionary: အိ, ရွေ့, နှိုက်, လည်းကောင်း). `ရ` "get" keeps its vowel in `ရသည် ရတယ် ရရှိ ရယူ` (ja̰, Wiktionary), unlike the reduced
first syllable of `ရထား`. `ဒေသ` is dèθa̰, but θə in `ဒေသနာ ဒေသစာရီ ပဒေသရာဇ်` (Myanmar-English Dictionary, MLC 1993, at SEAlang). Unit symbols in Latin letters after a number (`5 km`, `၅ km`) are the unit names of the Unicode CLDR.

## Known gaps

* Voicing is the largest error: whether a compound is close or open is lexical and not written (t/d, p/b, k/ɡ, s/z).
  `ချိုင်း` and `တောကြောင်` with dʑ are from the Burmese Wikipedia, "မြန်မာစကားသံဖွဲ့ပုံ" (2026-12-23); the scores above did not move.
* A Burmese word inside a text of another language is read without segmentation and loses its stacked letters.
* A Zawgyi word that is also possible Unicode Burmese is taken as Unicode when it stands alone.
