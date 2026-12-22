# Persian (`fa`)

Standard of Iran (Tehran). The script leaves `a e o`, doubling and the ezafe out, and `و ی ا ه` stand for several sounds. A reading
model (`fa.g2p`, 2.6 MB int8, in the wheel; `src/reader.rs`) writes the sentence in a sounded spelling, one letter for one sound, and
`data/rules/fa.rules` reads that: phones, stress, numbers, symbols. Marks the author wrote win over the model. Without the model file
the rules read the bare letters, which is not usable for speech.

Model: character transformer, 2.3 M parameters, trained 50 minutes by `tools/train_reader.py` on 474 000 sentences of
HomoRich-G2P-Persian (CC0) aligned letter by letter with their phonemes (`tools/fa_align.py`) and 46 000 isolated words from the same
rows. Every fifth sentence (sha256 of the text) was never trained on.

@TABLE@

- PER is over the letters of the phoneme strings without spaces, stress and glottal stops, `ow` = `o`; homographs are
  counted when the reading of the marked word is in the output.
- SentenceBench (github.com/MahtaFetrat, GPL) and the Tehran entries of WikiPron's `fas_arab_narrow` (CC BY-SA, filtered by
  `tools/collapse_fa.py`) are used for evaluation only. The classical `fas_arab_broad` list is another standard and is not scored.
- The first 1 500 held-out HomoRich sentences were read while tuning, so they count as dev; the test sentences are other ones.

Symbols: `ɑ a e o i u`, `ɢ` for ق and غ (one sound in Tehran), `ow` as `o` like espeak-ng.

Known gaps: the ezafe before an adjective that could also be a predicate, rare words and names, verbs with a detached prefix, colloquial
spelling. About half of the training sentences are machine-written (GPT-4o, by the dataset's own account), with the vowels of its authors.
