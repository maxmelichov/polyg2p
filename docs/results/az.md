# Azerbaijani (`az`)

Rules only (`src/az.rs`), Latin script (1991 orthography), no lexicon. espeak-ng's `az` notation:
`æ ɯ œ y` for ə ı ö ü, `dʒ tʃ ʃ ʒ` for c ç ş j, `ɣ` ğ, `ɡ` q, `ɟ`/`c` for g/k next to a front vowel
(`ɡ`/`k` next to a back one), dark `ɫ` for l next to a back vowel, stress on the last syllable but for listed exceptions.
Front/back is decided by the nearest vowel (the following one, else the preceding). `I İ` are read
as Turkish `ı i` (`lib.rs` lower-cases `az` like `tr`).

## Accuracy vs Wiktionary (WikiPron `aze_latn_narrow.tsv`)

`tools/eval_acc.py az --words` on the 3 927 all-letter headwords, with `tools/collapse_az.py`. The gold
is narrow and lists dialect variants per word (`kitab`: `citab`, `ctʰaf`, `tʃitab`); a word is
right when it matches any of them. The collapse is generous: it folds the palatal/velar stops (c ç k
ɟ ɡ ɣ), the voicing of obstruents, ɑ/a, ɔ/o, ts/tʃ, length and the geminates the gold simplifies
(`addım` -> `atɨm`).

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| all-letter gold headwords (3 927, uniform) | **94.0%** | 1.1% | 88.8% | 2.1% |
| wordfreq top words in the gold (47: `wordfreq` has a tiny az list) | 99.5% | 0.9% | 85.6% | 4.7% |

What the rule set gained over the first version (75.9%): word-final q as `x` (`almaq`) and the
collapse of geminates; applying q > x before consonants too lowered the score and was dropped.

## Known gaps

* Dialect variants and the hiatus glide (`ailə` -> `ajilæ`), loan words (`abonent`).
* Final q is `x` after a back vowel also in loans (`arxipelaq`).
* Unstressed vowel reduction and lengthening before ğ are not written.

## 2026-12-22: Wiktionary IPA with stress marks

The WikiPron files drop the stress marks, so stress was unmeasured until now. This set is the IPA of the Azerbaijani entries of en.wiktionary
(kaikki.org dump, CC BY-SA, evaluation only, not in the repository), split by sha256(word) % 5: bucket 0 is test, scored once on this date,
the rest is dev, which the rules were tuned on. Words: through `tools/collapse_az.py`. Stress: position of the stressed vowel, words of two
or more syllables whose entry marks it. Where this section and the text above disagree, this section is the current state.

| set | system | words right | stress right |
|---|---|---|---|
| dev (4,785 words, stress on 4,369) | before | 89.1% | 92.9% |
| dev (4,785 words, stress on 4,369) | after | 90.1% | 97.4% |
| dev (4,785 words, stress on 4,369) | espeak-ng | 84.0% | 87.4% |
| test (1,141 words, stress on 1,047) | before | 89.9% | 92.8% |
| test (1,141 words, stress on 1,047) | after | 91.1% | 94.5% |
| test (1,141 words, stress on 1,047) | espeak-ng | 84.4% | 88.3% |

Stress exceptions (roots, unstressable suffixes, loan endings, surnames in -ov -yev), stem-final q as x, n before a velar as ŋ.

## 2026-12-23: the orthoepy norms

"Azərbaycan dilinin orfoepiya normaları" (approved by the Cabinet of Ministers; full text at demokrat.az/news/80360) was read against the
rules. Changed, all at the end of a word or of a stem before a suffix that begins with a consonant:

| norm | reading | before | after |
|---|---|---|---|
| 3.12.1-2 | the final k of a native word of two or more syllables is the voiceless counterpart of y, `ç` | `çörək` tʃœɾˈæc, `birlikdə` biɾlicdˈæ | tʃœɾˈæç, biɾliçdˈæ |
| 3.10.1-2 | final b c d g are voiceless; a word of the shape VC or CVC keeps them (`ad`, `qab`) | `cavab` dʒavˈab, `ağac` aɣˈadʒ, `kəndlər` cændlˈæɾ | dʒavˈap, aɣˈatʃ, cæntlˈæɾ |
| 3.11.6-7 | the final q of loans is a stop, `k`: after a front vowel or a consonant, and in -loq | `müttəfiq` myttæfˈix, `şərq` ʃˈæɾx | myttæfˈik, ʃˈæɾk |
| 3.6 | yy in -iyyat -iyyət -iyyə is one `j` | `əhəmiyyət` æhæmijjˈæt | æhæmijˈæt |
| 3.3 | the first of qq is voiceless | `doqquz` doɡɡˈuz | dokɡˈuz |

A suffix counts as one only when its vowels agree with the stem and it has the form the last sound asks for, so `respublika` ɾespˈublika keeps its b; q is
`k` before a suffix only after a consonant or in a stem of two or more syllables, so `təqdim` tæɡdˈim and `iqlim` iɡlˈim keep `ɡ`.
`tək`, `türk` (one syllable) and loans (3.12.6: `mübarək`, `şərik`) keep `c`. A loan is known by a back and a front vowel in its last two syllables (`malik`, `katolik`,
`Mozambik`), or stands in a short list in `src/az.rs`: `şərik` of the norms, `müştərək` and `təbrik` of the same roots, and European endings (-fizik, -tnik, -mik ...). The norms voice b c d g again
before a word that begins with a vowel (3.10.3); the reading of a word does not look at its neighbour, so that is not written.
WikiPron `aze_latn_narrow.tsv` (4,034 one-word headwords, `tools/collapse_az.py`, which folds most of these pairs): 77.2% before, 77.6% after.

Not changed: the spoken forms of section 4 (`-dır` as `-dı`, `-lar` after n and s) and ç before k as `ʃ` (`seçki`), on which the norms are silent.

## Ordinals (2026-12-23)

`1978-ci`, `24-cü` are ordinals (...səkkizinci, dördüncü), and so is a Roman numeral before əsr: Unicode CLDR `common/rbnf/az.xml`.

## 2026-12-23

- An acronym with an ending keeps its letter names (`BMT-nin`), one read as a word stays a word (`NATO-nun`).

## 2026-12-23: more of the norms

"Azərbaycan dilinin orfoepiya normaları", Cabinet of Ministers, decision 175 of 18 June 2021 (nk.gov.az/uploads/doc/docs/old/39d505897d2486a4e586e85076392522.pdf). These points
were left out above and are now written:

| norm | reading | example |
|---|---|---|
| 2.3 | two equal vowels are one long vowel | `saat` sˈaːt |
| 2.5.1 | a glide in ai ia iə əi io | `ailə` ajilˈæ |
| 2.6 | unstressed o of Russian and European loans before the stress is a | `kollektiv` kallectˈiv, `kooperativ` kapeɾatˈiv |
| 3.8 | n before b m is m | `dinməz` dimmˈæz, `sənbə` sæmbˈæ |
| 3.9.1 | t of st xt ft şt is silent before a consonant suffix | `dostluq` dosɫˈux |
| 3.11.5 | q before a voiceless consonant is k | `nöqtə` nœktˈæ |
| 5.1 | abbreviations are read by the letter names | `ABŞ` ˌabˌeʃˈe |
| 6.4 | unstressed: person endings after a tense, -dı -mış -sa after a tense, -casına, -gil, -kən | `gəlirik` ɟælˈiɾiç |

Stress on the 77 examples of section 6.4: 36 right before, 75 after. The WikiPron dev words (3,418, strict fold) fall from 79.1% to 78.3%: its entries keep the spelled n in
`görünmək`, the o in `voleybol` and no glide in `şair`, where the official norm says otherwise.

## 2026-12-23: faults of the text pass

SSRİ is said by its letters; a case ending after a currency sign joins the noun (`5 $-ı`).
