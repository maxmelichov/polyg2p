# Tagalog (`tl`, also `fil`, `tgl`)

Rules (`src/tl.rs`) and a compiled-in stress list (`data/tl_stress.tsv`). The spelling is phonemic apart from the stress and
the word-final glottal stop, which it does not write. Letters: a glottal stop word-initially before a vowel, after a hyphen
or apostrophe and between two vowels (`paalam` paʔˈalam, `tao` tˈaʔo, `mag-aral`); `ng` `ŋ`, `ñ` `ɲ`, `r` `ɾ`, `y` `j`, `n` before
`k g` `ŋ`, `mga` maŋˈa, loan letters `c ch ll sh ts f j q v x z` by their Spanish/English values. In names `que qui` is `ke ki`, `ck` `k`, `ll` at the end or
before a consonant `l`, doubled `f n r s t z` one sound, `th` at the start or end `t`, and `y` with no vowel beside it `i` (`Enrique`, `Ricky`,
`Moll`), as in the Wiktionary transcriptions. `gue gui` are `ge gi` (`Aguila` keeps its vowel, `Benguet` beŋɡˈet).

Numbers after the KWF "Manwal sa Masinop na Pagsulat" (2014, https://kwfwikaatkultura.ph/wp-content/uploads/2024/05/Manwal-sa-Masinop-na-Pagsulat.pdf):
`ika-3` ikatlo, `ika-16 na siglo` ikalabing-anim na siglo, `Felipe II` Felipe ikalawa, `Kabanata IV` Kabanata apat, `5%` limang porsyento, a dash between
numbers `hanggang`, the decimal point `punto`.

Stress and final glottal stop come from (1) about 8,650 words and roots of two public-domain dictionaries (Bloomfield 1917,
Calderon 1915) and the authors' own list; (2) the affixes: prefixes, infixes and reduplication keep the root's stress,
a suffix moves it on (`basa` -> `basahin`), the linker `-ng` keeps it; (3) the shape of the word (Spanish endings, a
closed penult in native words), else the penult. Particles (`ang ng sa na at ay`) carry no stress mark.

espeak-ng has no Tagalog or Filipino voice, so there is no baseline and no notation to copy: the symbols
are standard IPA, `ˈ` before the stressed vowel.

## Accuracy vs Wiktionary (WikiPron `tgl_latn_broad.tsv`)

`tools/eval_acc.py tl --no-espeak` with `tools/collapse_tl.py`: the final `ʔ` is dropped on both sides,
the gold's `iya`/`uwa` -> `ia`/`ua` glide dropping is folded, stress is not in the gold.

| set | polyg2p word acc | PER |
|---|---|---|
| top 20k frequent words found in the gold (8 353, frequency-weighted; `wordfreq` maps `tl` to `fil`) | **99.4%** | 1.5% |
| every gold word (`--all`, 25 861, uniform; 2026-12-23) | **94.4%** | 1.2% |

2026-12-22; before that date 98.8% and 92.3%. The spelling of names came after this table: 19,442 -> 19,558
of the 20,770 development words (sha256 % 5 not 0) are right. `ge gi` for `gue gui` (2026-12-23): 94.2% -> 94.4% of them.

## Stress and the final glottal stop (2026-12-22)

`tools/tl_stress_eval.py GOLD` on the transcriptions of English Wiktionary's Tagalog entries (kaikki.org extract, CC BY-SA,
evaluation only), split by sha256(word) % 5 before reading any error; bucket 0 is the test part, scored once. A word is
right when it matches any listed pronunciation. "all" = phones, stress and final glottal stop together. No espeak voice.

| set | weights | phones | stress | final glottal | all | all before |
|---|---|---|---|---|---|---|
| dev (19 969 lower-case words) | uniform | 97.8% | 81.2% | 96.0% | **76.7%** | 52.5% |
| dev | word frequency | 99.5% | 98.1% | 99.5% | **97.7%** | 67.0% |
| **test** (4 872 lower-case words) | uniform | 97.6% | 80.8% | 95.9% | **75.9%** | 51.3% |
| **test** | word frequency | 99.7% | 98.8% | 98.8% | **97.9%** | 88.3% |
Before, stress was always penultimate (59.0% uniform, 72.8% by frequency).

## Text pass

`₱150.00` isang daan at limampung piso, the linker between a numeral and its noun (`15 taon` labinlimang taon, `4` apat na),
clock times and ages with Spanish numerals (`3:30` alas tres i medya), units, phone numbers, titles (`Gng.`). Unit tests only.

## Known gaps

* Stress of rare words outside the list, mostly affixed verbs whose root has two readings; about one in five uniform.
* Stress homographs (`kita` you-and-I / income, `basa`, `baka`, `puno`) take one reading; the context is not used.
* e/i and o/u free variation (`pagkain` e or i) is read as written; English loans are read by letter apart from a short list.
