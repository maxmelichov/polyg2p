# Turkish (`tr`)

Rules only (`src/tr.rs`), no lexicon or model. Notation follows espeak-ng's `tr`
voice; pronunciations follow the orthography and standard Istanbul Turkish.

## Accuracy vs Wiktionary (WikiPron `tur_latn_broad.tsv`, 12.3k entries)

`tools/eval_acc.py tr` with `tools/collapse_tr.py` (both outputs and the gold
collapsed to a broad phone set: lax/tense vowel allophones, dark l, tap/trill,
palatal k/g, aspiration, length and the several spellings of ğ are folded;
ö/ü share one broad symbol because espeak writes lax ü as `ø`).

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| most frequent words found in the gold (6 400 of the top 60k, frequency-weighted) | 99.5% | 0.3% | 99.7% | 0.3% |
| whole gold lexicon (11 582 words, uniform) | 98.7% | 0.3% | 98.7% | 0.3% |

Turkish spelling is phonemic, so both systems sit at the ceiling of this gold.
(Capital dotless `I`, as in `Irak`, was read `i` when this table was made; it is `ɯ` now.) The one word we get and
espeak doesn't is `Kocaeli` (espeak reads `ae` as `ɛj`).

Remaining mismatches on the full lexicon are gold artefacts and foreign words:
English loans transcribed as English (`online`, `like`, `cool`, `chat`),
gold vowel fronting (`sosyal` → `sosjel`, `taze` → `teze`), epenthesis in
clusters (`prens` → `pirens`, `trans` → `tɯrans`), final devoicing (`Bob` →
`bop`), h-dropping variants (`müthiş` → `mytiʃ`), and `-eceğim` contracted to
`-icem`.

## Notation (espeak `tr` conventions, verified on the 20k most frequent words)

* Vowels: `a ɯ e i o œ u y`; `i u o e ü` are written lax `ɪ ʊ ɔ ɛ ø` in a closed
  syllable and in the word's last syllable; `e` → `æ` before a coda `m n l`
  (`gel` → `ɟˈæl`, `her` → `hˈɛr`); `ö` is always `œ`.
* `l` → `ɫ` before a back vowel or after one in a coda; `r` → `ɾ` between
  vowels; `g` → `ɟ` next to a front vowel; `k` stays `k` (espeak writes `c`
  only in its `-ken` rule and number words).
* `ğ`: lengthens a preceding back vowel (`dağ` → `dˈaː`), merges `ağa oğo uğu`
  into one long vowel (`ağaç` → `ˈaːʧ`), is `j` after `e`/`i` (`değil` →
  `dˈejɪl`), `ɯɯ` after `ı` (`çığ` → `ʧˈɯɯ`, as espeak prints a long `ɯ`).
* Doubled stops are one phone plus length (`etti` → `etːˈɪ`); `ll nn ss rr` stay
  double, as in espeak.
* Circumflex vowels are long and never laxed (`hikâye` → `hikaːjˈɛ`, `millî` →
  `mɪllˈiː`); espeak drops the length — kept deliberately.
* Stress: `ˈ` right before the stressed vowel (`kitˈap`, `ˈankaɾa`). Final by
  default; pre-stressing suffixes move it left: `-(i)yor` (`ɟelˈijɔr`), negative
  `-me/-ma` with its verbal continuations (`ɟˈælmedɪ`, `ˈɔɫmadan`, `jˈapmamak`),
  `-ken`, instrumental `-(y)le`, copular `-dir`, copular/aorist person endings
  after a vowel (`ijˈijɪm`, `ɟelˈɪrsinɪz`). Clitics `ve ki de da mi …` carry no
  mark, `ile veya yoksa` a secondary one. ~190 words with lexical non-final
  stress (place names by Sezer stress, adverbs, question words, kinship terms,
  loans) are listed in `src/tr_roots.rs`; they keep their stress before case suffixes
  and after an apostrophe (`Ankara'da` → `ˈankaɾada`).
* Agreement with espeak on the 20k most frequent words after collapsing the
  affricate ligatures: ~69% exact; nearly all remaining differences are stress
  placement (espeak treats every final `-ma -me -la -le -ra -re -ce` as an
  unstressed suffix, giving `sɔnrˈa` but `ˈœjle`, `ɟˈedʒɛ`, `dˈeɾedʒɛ`).
* Numbers (`cardinal`: `bin`, never `bir bin`; `bir milyon`), decimal `virgül`,
  symbols (`%` → `yüzde`, `€` → `avro`, `£` → `sterlin`, `=` → `eşittir`),
  letter names for acronyms (`TBMM` → `tˌɛbˌɛmˌɛmˈɛ`).

Speed: 20k words in 0.05 s (CLI, single core).

## Known gaps

* Stress for negative `-ma/-me` is decided by surface shape (consonant-final
  stem + verbal suffix chain), so a few nouns are pre-stressed (`hurma` and
  friends are in the lexicon; others may slip).
* Foreign names are read letter by letter with Turkish values (`new` → `nɛv`).
* Palatal `k` before front vowels is not written (espeak convention).

## 2026-12-22: Wiktionary IPA with stress marks

The WikiPron files drop the stress marks, so stress was unmeasured until now. This set is the IPA of the Turkish entries of en.wiktionary
(kaikki.org dump, CC BY-SA, evaluation only, not in the repository), split by sha256(word) % 5: bucket 0 is test, scored once on this date,
the rest is dev, which the rules were tuned on. Words: through `tools/collapse_tr.py`. Stress: position of the stressed vowel, words of two
or more syllables whose entry marks it. Where this section and the text above disagree, this section is the current state.

| set | system | words right | stress right |
|---|---|---|---|
| dev (11,666 words, stress on 8,642) | before | 97.1% | 85.5% |
| dev (11,666 words, stress on 8,642) | after | 97.1% | 88.2% |
| dev (11,666 words, stress on 8,642) | espeak-ng | 97.1% | 76.9% |
| test (2,891 words, stress on 2,121) | before | 97.0% | 85.8% |
| test (2,891 words, stress on 2,121) | after | 97.0% | 86.1% |
| test (2,891 words, stress on 2,121) | espeak-ng | 97.0% | 77.3% |

Every stress candidate of the word is collected and the leftmost wins; a root list (`src/tr_roots.rs`, written from general knowledge) holds
exceptional roots and long vowels. On the literature examples of the MIT package turkce-vurgu (`tests/literatur.tsv`, read during the work, so a
development set): suffix and root rules 87 of 90 (before 53, espeak 46), its dictionary words 43 of 43 (26, 8), Sezer names given in lower
case 12 of 33 (6, 11). Long vowels of Arabic and Persian loans are written in open syllables: the length pattern is right on 568 of 1 143 dev words with a gold long vowel (before 173), with
false length on 86 of 9 819 (before 48); on test 112 of 289 (before 47), false 20 of 2 417 (before 17).

**The gain in stress is mostly the root list, and the list was completed on dev**: on test the types gain only 0.3 points.

## 2026-12-23

- An acronym with an ending keeps its letter names (`ABD'nin`, `TBMM'de`; TDK, Kısaltmalar), one read as a word stays a word (`NATO'nun`). Roman numerals are ordinals: `XIX. yüzyıl`, `II. Abdülhamit`, `I. Dünya Savaşı` (tr.wikipedia.org Roma_rakamları).

## 2026-12-23: faults of the text pass

tel. telefon, yak. yaklaşık.

## 2026-12-25: frequent words

- The final l of loans whose endings are front is clear (`rol`, `normal`, `kabul`, `hayal`; list `CLEAR_L`), and so is l after a first consonant (`plan`, `klasik`), before â (`hâlâ`) and in `İslam`. `kk` before â is palatal (`dükkân`). Foreign `sca sco` has k (`disco`).

## 2027-01-01: words, short forms and loans

- 60 more roots and adverbs with a stress of their own.
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).

WikiPron, development words (9,279; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 98.8% | 99.7% |
| now | 98.8% | 99.7% |
