# Indonesian (`id`)

Rules only (`src/id.rs`, no lexicon, no model) plus a ~560-entry table of
stems for the one real ambiguity of the spelling, the letter `e` (schwa vs
front vowel). Notation follows espeak-ng's `id` voice; pronunciations follow
Wiktionary (WikiPron) where the two disagree.

## Accuracy vs Wiktionary (WikiPron `ind_latn_broad.tsv`)

`tools/eval_acc.py id` with `tools/collapse_id.py` (folds lax vowel
allophones ɪ ʊ ɛ ɔ, diphthong spellings aɪ / a i̯, the glottal stop WikiPron
writes for final k and before initial vowels, unreleased stops, espeak's ç for
sy, hiatus glides ija/uwa, n before palatal affricates, stress).

| set | polyg2p word acc | polyg2p PER | espeak word acc | espeak PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold, frequency-weighted (8 250 words) | **99.6%** | **0.5%** | 88.4% | 2.8% |
| every gold word (`--all`), uniform weights (2026-12-23) | **91.7%** | **1.5%** | 78.8% | |

2026-12-22: `--all` 90.6% -> 91.6% (273 words gained, 82 lost) by reading `e` as taling in learned words, recognised by their
ending (`reduksi`, `turbulensi`, `degenerasi`, `stasioner`); `er` before a vowel stays schwa (`koperasi`). Development scores.

The e-table was derived from the same gold (aggregate statistics: for each
written `e` of each word, schwa or not, grouped by stem), so the numbers
above are in-sample for the ~560 stems it holds. Held-out estimate (2-fold
cross-validation over the gold words containing `e`, table built from one
half, scored on the other): e-words correct 92.2% (rules only) -> 94.9%
(rules + the half-table), frequency-weighted; uniform 77.1% -> 78.3%. A
frequent word is almost always in the table; a rare unseen word with `e`
is right about three times out of four.

## What the module does

- **Consonants**: `c j ny ng ngg sy kh` -> `tʃ dʒ ɲ ŋ ŋɡ ʃ x` (espeak's
  symbols; espeak writes `ç` for sy), `y` -> `j`, `q` -> `k`,
  `x` -> `ks`, `v f z` kept (`vˈidɛo`, `zˈaman`), `sh ch th dh bh gh ph`
  -> `ʃ tʃ t d b ɡ f` (loans and old spelling: Yudhoyono, Thamrin, Soekarno
  with `oe` -> `u`), `c` before a stop, a nasal or `s`, and `ck` -> `k` (names: Auckland, Rockhampton; EYD V,
  "Serapan Umum", rule 11: English c before a consonant is k; `cr cl` stay `tʃ`), doubled consonants -> one (`ˈalah`), `nny` keeps
  the n (`laɪnɲa`). Final k stays `k` (espeak), except in 14 everyday words with a
  glottal stop (tidak tˈidaʔ, gak, banyak, bapak, kakak); the gold's `ʔ` is folded.
- **Vowels**: `ai au` -> `aɪ aʊ` (one syllable, as espeak counts them;
  `oi` is two), other sequences are hiatus (`dˈia`, `kəluˈarɡa`, `sˈaat`),
  `o` -> `ɔ` before r (`ˈɔraŋ`, `nˈomɔr`), taling e -> `ɛ`, pepet -> `ə`.
- **e / ə** (the hard part), decided per written `e`:
  1. the whole word, then the word without `-nya`, `-kan/-an/-i`, then with
     up to three derivational prefixes peeled (`memper- diper- ber- ter-
     per- me(m/n/ng/ny)- pe(m/n/ng/ny/l)- ke- se- di-`), is looked up in
     `E_TABLE` (stems with their e-pattern; `=`-keys match whole words only,
     so `=desak` is `dɛsak`);
  2. otherwise prefix e's are schwa and the stem follows rules:
     non-final `e` is schwa unless the stem looks foreign (onset cluster
     `pr tr kr st sp…`, obstruent cluster after e `kn kt ks pt`, letters
     f/v/z/q) or stands in hiatus, before `w`, or before `h`+vowel
     (`daɛrah`, `lɛwat`, `sɛhat`); word-initial `e` + nasal in a short
     word is schwa (`əmpat`, `ənam`), otherwise `ɛ` (`ɛkonomi`); a final
     closed syllable has `ɛ` (`-en -et -ek -es -el -eh`) except `-er`/`-em`
     (`sˈumbər`, `sˈistəm`); a final open `e` is `ɛ` in two-syllable
     stems (`sˈorɛ`, `kˈuɛ`) and schwa in longer ones (`pɛriˈodə`,
     `-isme`); monosyllables have `ɛ`.
- **Stress**: `ˈ` right before the vowel of the penultimate syllable,
  or of the last one when the penult has schwa (`təlˈah`, `bənˈar`,
  `səmbˈilan`); `ˌ` on every second non-schwa syllable before it
  (`mˌanusˈia`, `ˌunivərsˈitas`). Function words follow espeak: `yang dan
  di ke si` unstressed, `dari untuk pada atau bahwa adalah sebagai` with
  `ˌ` only. Hyphenated reduplications are two stressed words
  (`ˈɔraŋ ˈɔraŋ`).
- **Numbers**: `nol satu … sembilan`, `sepuluh sebelas`, `X belas`, `X
  puluh`, `seratus`, `seribu`, `satu juta / miliar / triliun`; decimal
  separator `koma` (3,5 -> `tiga koma lima`; `1.500` is a thousands
  group). Symbols: % persen, $ dolar, € euro, £ paun sterling, & dan,
  + plus, @ at, ° derajat, = sama dengan.
- **Letters and abbreviations**: letter names (`a be tʃe de e ɛf ɡe ha i
  dʒe ka ɛl ɛm ɛn o pe ki ɛr ɛs te u fe we ɛks je zɛt`) for acronyms (DPR,
  PBB) and vowel-less tokens (`tv`); ~45 written abbreviations expanded
  (yg, dgn, dll, dsb, tsb, tdk, krn, spt, jl, rp, km, kg, cm, bpk, no, …).

- **Text pass** (shared with Malay): `Rp 2,5 juta` dua koma lima juta rupiah, `US$100`, `buku2` buku-buku, `5-10` sampai, `1/2`
  setengah, `25°C`, `Perang Dunia II`, `Dr.` / `dr.`, and respellings of about 25 foreign names (`facebook` fesbuk). Unit tests
  only; not measured on running text.

## Where espeak is wrong and we differ on purpose

- espeak guesses `e` with its own heuristics and gets the frequent words
  wrong in both directions: `mərˈɛka` is right but `tərsˈɛbut`,
  `pˈɛrnah`, `kˈɛtʃil`, `tʃˈɛpat`, `lˈɛbih`, `bˈɛsar`, `sˈɛdaŋ`,
  `tˈɛmpat`, `pˈɛrlu` should have schwa, and `ˈoləh`, `kˈakək`,
  `ˈidə`, `kˈodə`, `ˈokə`, `prəsˈidən` should have `ɛ`. Its word
  accuracy on frequent words is held down almost entirely by this.
- espeak reads `oi` (`ambˈoi`), `ei` and loans like `quran` (`kwrˈan`)
  oddly, writes `səɹˈibu` for seribu (an English r), glues number
  words into one token (`dˈuapˌuluhsˈatu`) and stresses `ˈəmpat` on a
  schwa; we give separate words and `əmpˈat`.
- espeak spells `yg`, `dll`, `tv` as letters; we expand the written
  abbreviations.

## Known gaps

- The e-table is lexical: an unseen stem with taling e in a non-final
  syllable (`sepeda`-type words) gets schwa unless a loan signal fires.
  Non-final `e` before `r` is the least predictable context (`seperti`
  vs `materi`).
- Final voiced stops are kept (`klub`, `sebab`); WikiPron devoices a
  few (`klup`, `ɡaip`) but keeps most, and espeak keeps all.
- Schwa deletion in fast speech (`karna`, `məntri`, `filəm` epenthesis)
  is not modelled; the gold lists both forms for some words.
- English words (`break`, `sound`, `weight`) are read as English in the sounds of Indonesian (`brˈek`, `sˈaʊnd`, `wˈet`;
  `src/english_run.rs`); a loan that Indonesian has in the same spelling (`area`, `diet`, `episode`) keeps its letter values.
- Stress on `-nya`/`-lah` forms follows the whole word (`rumˈahɲa`), as
  espeak does; some speakers keep the stem stress.

## 2026-12-23

- `abad XX` abad kedua puluh, `Perang Dunia II` Perang Dunia Kedua, I is pertama (id.wikipedia.org Angka_Romawi). After a title (`Paus Yohanes Paulus II`, `Ratu Elizabeth II`) and in
  `Hamengkubuwono X` the number is an ordinal too (https://www.gramedia.com/literasi/angka-romawi/).
- `ê` and `ĕ` in the text are ə, `é è` the e sounds, whatever the word list says (EYD V, https://ejaan.kemendikdasmen.go.id/eyd/penggunaan-huruf/huruf-vokal/).

## 2026-12-23: faults of the text pass

E table checked against Wiktionary: beri and perang have ə (they stood as e); merah, hebat, tempe have e.

## 2026-12-25: frequent words

- `sy` and `sh` are `ʃ`, the sound of the language (espeak-ng writes `ç`), and only before a vowel (`system`, `jessy` have `s`). `dekat` ə, `tema` `metode` `mode` e, `keren` kərˈɛn.

## 2026-12-31: e and ə

43 more or corrected stems in the table of `src/id.rs`, each with the same vowel in the g2p-id list of ê words (MIT; 27), WikiPron's development words (39) or the Malay ipa-dict (MIT; 11). 80 names spelled with c read as their Indonesian spelling (`america` as
`amerika`): 71 follow the spelling rules for loans of EYD V (c before a, o, u or a consonant is k, before e, i, y is s; https://ejaan.kemendikdasmen.go.id/eyd/unsur-serapan/umum/), 9 have the reading or the adapted spelling in one of the lists. Stems and names without such
a source were taken out again (17 and 24). WikiPron development score unchanged at 93.0%. What is left is word by word: no spelling rule with a gain of five words was found, and a regression trained on an MIT word list did worse than the rules.

## 2027-01-01: words, short forms and loans


WikiPron, development words (14,376; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 91.4% | 99.2% |
| now | 93.0% | 99.2% |
