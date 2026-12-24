# Vietnamese (`vi`)

Rules only (`src/vi.rs`). `vi` is the Northern (Hanoi) standard; `vi-vn-x-south` (also `vi-sgn`, `vi-south`) is Saigon and
`vi-vn-x-central` (also `vi-hue`, `vi-central`) is Hue, with the same tone digits and symbols. A written syllable is parsed into initial +
nucleus + final + tone; there is no lexicon. Notation is espeak-ng's `vi` voice: tones as digits and
`ɜ` right after the nucleus (ngang `1`, or `7` on the last stressed syllable of a clause; huyền `2`, sắc `ɜ`, hỏi `4`, ngã `5`, nặng `6`), `y` for ư,
`e-` for `a` before `ch nh`, `t̪` for `t`, the 40 function syllables espeak leaves unstressed take `ˌ` (their level tone is always `1`).
The level tone follows espeak: `1` inside a clause and `7` on the last stressed syllable before `, ! ? : ;` or the end of the text
(`xin chào các bạn` sˈi1n …, `xin` alone sˈi7n), checked against espeak on 16 sentences (every tone digit equal). `c` after
`uô` stays `c` (`quốc` kˈuəɜc, `buộc`), after a lone `o`/`ô` it is `k` (`học`, `sốc`), as espeak. A hyphenated compound is read syllable by syllable.

## Accuracy vs Wiktionary (WikiPron `vie_latn_hanoi_narrow.tsv`)

`tools/eval_acc.py vi` with `tools/collapse_vi.py`. The collapse compares the tone *sequence* of a
word (not where in the syllable a source writes it), rewrites the gold's Hanoi allophony to espeak's
spelling (`ə w ŋ͡m` -> `o ŋ`, `a j ŋ̟` -> `e- ɲ`, the glottal stop before vowel-initial syllables is
dropped) and folds c/k, ɓ/b, ɨ/y, tʰ vs t̪.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold (4 207, frequency-weighted) | **99.9%** | 0.5% | 74.5% | 6.5% |
| every gold entry without a space (`--all`, 5 954, uniform) | **96.6%** | 2.2% | 72.7% | |

The rules were tuned on this list, so both scores are in-sample.

2026-12-22; before that date 99.4% and 92.3%. The gain is loanwords, which are now cut into Vietnamese syllables with
tones, and `ưu ươu` read `iw iəw` as in Hanoi (espeak and the gold agree for `ưu`).

## Saigon and Hue

Gold: WikiPron `vie_latn_saigon_narrow.tsv` and `vie_latn_hue_narrow.tsv` (CC BY-SA, evaluation only), split by
sha256(word) % 5, bucket 0 = test. `tools/collapse_vi_region.py` compares tones and broad phones and folds espeak's own
spellings of the same sounds. The aggregate table of rime correspondences that the rules were written from was counted
over the whole file, test words included; single errors were read on the dev part only.

| set | n | polyg2p | espeak |
|---|---|---|---|
| Saigon dev | 21 860 | **99.1%** | 58.5% |
| Hue dev | 21 860 | **99.0%** | 66.5% |
| Saigon **test** | 5 638 | **98.8%** | 58.5% |
| Hue **test** | 5 638 | **98.8%** | 66.5% |
What differs from Hanoi: `tr` ʈ, `ch` c, `r` ɹ (Saigon) ʐ (Hue), `d gi` j, `v` j in Saigon; final `n t` are ŋ k except after
i ê; `anh ach` an at̪ (Hue anh ɛɲ), `inh ich` yn yt̪; `ông ong` əwŋ awŋ; `hỏi` and `ngã` are one tone (4); `hoa` waː and
`quốc` wək in Saigon. The gold is Wiktionary's rule module, so agreement shows the same system, not a speaker.

## Known gaps

* No tone sandhi and no sentence-level reduction beyond the 40 function syllables.
* Loanwords and names follow general rules (a stop closes a syllable with sắc, l closes as n, r before a consonant is
  silent) and a list of about 80 respellings (`facebook` phây búc); other English names are read by their letters.
* A Vietnamese word written without its diacritics (`Nguyen`, `Truong`) is read as the spelling with one vowel marked
  that makes it a syllable (Nguyên, Trương), before the loanword rules.
* Acronyms are spelled except for the list in `src/norm.rs`; the gold expands many of them.
* The gold's Hanoi allophones (`w ŋ͡m`, `k͡p`, palatal glides) are not written, as in espeak.
* Numbers in the regional variants use the Northern words (`nghìn`, `mốt`), not Southern `ngàn`.

## Text pass (2026-12-22)

`8h30` and `15:30` (giờ), `12/3/2024` and `25/12` (tháng, năm), `1/2` (phần), `5-10` (đến), `tháng 4` / `thứ 4` (tư), phone
numbers digit by digit, Roman numerals after `thế kỷ` and similar words. Checked by unit tests; no public labelled set
with a usable licence was found, so its accuracy on running text is not measured.
