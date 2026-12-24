# Nepali (`ne`)

A letter tagger, with rules as the fallback (`src/ne.rs`; Brahmic decoder `src/indic.rs`, segment / stress code of `src/hi.rs`).
Notation is espeak-ng's (`ʌ` stressed / `ə` unstressed inherent vowel).

Attached case markers and postpositions (`-को -का -की -ले -मा -लाई -बाट -देखि -सम्म -सँग -हरू` ...) are split off
before the tagger or the rules read the word: the stem is read as a free word (its final schwa goes, `कलमले kʌləmle`) and
keeps the stress; the markers are unstressed clitics.

## Rules (fallback)

* Inherent vowel `ʌ`; `ऐ औ` are `ʌi ʌu`; `ऋ` `ri`; no vowel length.
* `च छ ज झ` = `ts tsʰ dz dzʰ`; `श ष स` = `s`; `व` = `w`, `b` after a nasal (`संवाद`).
* Medial schwa deletion in VC_CV, right to left (`तरकारी tʌrkari`, `मतदान mʌtdan`), except before a
  word-final open CV (`रचना rʌtsʌna`, `जनता dzʌnʌta`). The final schwa is dropped after a vowel or a single
  consonant and kept after a conjunct or `ं`+C. Counts on the gold: after a vowel sign 354 dropped / 66 kept; after cons+schwa
  173 / 13; after a cluster 38 / 96.
* `ज्ञ` is `ɡj` (`ज्ञान`).
* `ड ढ` are the flaps `ɽ ɽʰ` after a vowel (`पहाड pʌhaɽ`), not doubled (`अड्डा`) and not after a consonant.
* `न्` and `ं` take the place of a following stop (`झन्डा ɳɖ`); geminate `च्छ` is `t` + `tsʰ`.

## 2026-12-22: letter tagger

Words are read by a letter tagger (`src/lettag.rs`): every letter picks a phone string out of the ones a dictionary shows for
it, by an averaged perceptron over the letters around it and the readings already chosen, with beam search. The model
(`data/ne.ltag`, about 0.6 MB, compiled in) was trained by `src/bin/lettag_train.rs` on four fifths of the Nepali pronunciation dictionary of
Google's language-resources (CC BY 4.0, see NOTICE; `tools/google_lex.py` converts it). The words are split by sha256(word) % 5:
bucket 0 is `test`: not trained on, scored once, never used for a rule or an error list (a few rows of the raw file were seen before the split was made). The rules below read only what holds a letter the model does not know.

A nasal sign takes the place of the stop after it by rule (`झन्डा ɳɖ`). The source doubles every consonant before another one
(`put.trə`); that is automatic in the language, is not written by Wiktionary or espeak-ng, and was taken out before training and scoring.

| set | before | after | espeak-ng |
|---|---|---|---|
| Google dictionary, test (9 626 words, scored once) | 63.8% | 91.5% | 41.3% |
| Wiktionary, all 2 081 | 71.6% | 76.7% | 44.0% |

Google verbaliser cardinals, test: 91.4% -> 94.8% of 58; the rest are other accepted spellings of the number words.

Weak: loans and names outside the dictionary; the Wiktionary list agrees with the dictionary on only about 74% of the words they share.

## 2026-12-23: क्षि

`क्षि` is `kʦʰi` (`दक्षिण dʌkʦʰiɳ`, `रक्षित ɾʌkʦit`); the glide of `क्ष` is read before other vowels (`कक्षा`). Source: Wiktionary (`दक्षिण dʌt̚t͡sʰiɽ̃`; four of five
such words have no glide), read 2026-12-23. The dictionary writes both (28 of its 44 development words with the glide), so the rule costs 28 of
38 837 development words there (99.0% -> 98.9%); the test figure above is from before the rule and was not scored again.
A final `य` after a vowel keeps its schwa (`समय sʌməjə`): the dictionary writes it in nearly all such words, Wiktionary does not (`समय sʌmʌe̯`).

## Accuracy vs Wiktionary (WikiPron `nep_deva_narrow.tsv`, 2 081 words after the letters-only filter)

The only Nepali list is narrow, so `tools/collapse_ne.py` drops breathy-voice, release, glide and centring
marks, merges length and `ʌ/ə/ɐ`, and drops aspiration on voiced stops (the gold writes it as breathy
voice on the vowel in some entries and as `ʱ` in others).

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 76.7% | 5.8% |
| espeak-ng | 44.0% | 21.0% |

Weakest of the set: the list holds several spellings / dialect variants per word and lexical choices
the rules cannot see (`व` as `b` or `w`, final `ə` after a vowel sign, `ya` -> `e`).
No held-out split; rules were tuned on this list.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py ne --all`).

Stress `ˈ` is written before the stressed vowel (espeak placement); a stressed schwa keeps its nasalisation.

## Numbers and symbols

`cardinal()` returns real number words (Indian grouping with Nepali's irregular 0-99 list, `सय`, `करोड`, `अर्ब`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.

## 2026-12-23

- Case endings written after digits join the number, and a year is said in hundreds (`1995मा`).

## 2026-12-23: nasal vowels, flaps, readings the spelling rules out

* A nasal vowel is a vowel for the stress: `पाँच pˈãʦ`, `आँखा ˈãkʰa` (no mark or a misplaced one before). `ऐ औ` are one nucleus: `मौर्य mˈʌuɾjə`, was `məˈuɾjə`.
* `ड ढ` after a vowel are `ɽ ɽʰ` (`पहाड`, `गाडी ɡaɽi`, `पढ्नु`). Source: Acharya 1991 and Khatiwada 2009, cited in en.wikipedia.org "Nepali phonology".
* `ं` over a sign that rises above the line is written for `ँ` (`भनें`, `गरें`, `बैंस`; ne.wikipedia.org "अनुस्वार"): a nasal vowel (`पैंसट्ठी pəĩsˈʌʈʈʰi`, was `pəims-`). Before a stop only with `ऐ औ` (`चौंतीस`), and not
  before `क`-`घ` (`बैंक`); `केंद्र` keeps its `n`.
* Put right after the tagger: `इ उ` after a vowel are `i u` (`पिउनु piunu`, was `piaunu`; `तेईस teis`); a nasal sign has no vowel of its own (`पहेंलो`); the doubled consonant of the dictionary no longer appears before
  a cluster (`स्वतन्त्रता swətʌntɾəta`, was `-nttɾ-`); every letter of a long run is read (`आआआ`). `काठमाडौँ`, `काठमाडौं` and `काठमाण्डु` are all `kˈaʈʰmaɳɖu`
  (en.wiktionary.org "काठमाडौँ", which marks the reading by the letters, `kaʈʰmaɽʌ̃u`, as orthographical).
* `रु. ५००`, `रू ५००` are read as `५०० रुपैयाँ`, `कि.मि.` as `किलोमिटर`; the money word comes after the whole amount (`रु १० लाख`: `१० लाख रुपैयाँ`, `रु १० लाखको`: `१० लाख रुपैयाँको`); `ने.रु.` is `नेपाली रुपैयाँ`.
* The fold, notation: a long consonant is written doubled (`nː` = `nn`; single and doubled are kept apart); the list's `t̠ d̠` after `स` are `ʈ ɖ` (the fallback rule that made them dental is gone); its `ɽ̃` is `ण`; `न` after a retroflex stop is retroflex by place. `ɽ` and `ɾ` are now kept apart, which is stricter.
  A judgement, not notation: `ɽʰ` = `ɽ`, as `bʰ dʰ ɡʰ ɖʰ` = `b d ɡ ɖ` already were, so the breath of voiced stops and flaps is not scored.

| development words (sha256 % 5 > 0) | before | fold | rules |
|---|---|---|---|
| read while working (1 106) | 76.7%, 5.8% phone errors | 80.7%, 4.9% | 85.1%, 3.9% |
| not read (571) | 76.2%, 5.9% | 80.7%, 4.8% | 84.6%, 4.1% |

The third that was not read was scored with every candidate, so both are development figures.

The list is made by a script too (`Module:ne-IPA` of Wiktionary) and writes fast speech. What is left (165 of the words read): 47 without `h` (`पहाड paːɽ`), 31 with `e` for `य` + schwa (`मुख्य mukʰːe`),
37 with a last or inner schwa that the spelling page of nepalilanguage.org/pronounce/inherent-vowel/ has silent (`जुन`, `खीर`) or that nobody respelled, 7 with `o` for `व` + schwa. The careful reading is kept.
