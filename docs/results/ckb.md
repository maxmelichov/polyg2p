# Sorani Kurdish (`ckb`)

Rule file `data/rules/ckb.rules`: Kurdish Arabic alphabet. The only vowel the script leaves out, the short i (bizroke, `ə` here), is
put where the consonants need it (`[post]`: sonority of the coda, no initial clusters but `Cw Cj`, the subjunctive `بـ` in compound
verbs). `و`, `ی` are vowel or glide by their neighbours; initial `ر` is the trill. Numbers, symbols, Arabic digits. An ending
typed on digits is part of the number word (`5ی` peːnʤiː, `2008دا`); the endings are listed in the rule file (S. Ahmadi, *A Formal
Description of Sorani Kurdish Morphology*, 2021), any other word typed on digits stays a word (`5دۆلار`). The ordinal is `-am`, after
a vowel `-ham` (`18ەم` haʒdaham; the Sorani Wikipedia writes هەژدەهەم, نۆزدەهەم).
Sources: numbers: UniNum (Ritchie et al. 2019, CC BY 4.0), Wiktionary, R. Izadifar in E. Chan, "Numeral Systems of the World's Languages"; Thackston *Sorani Kurdish*, McCarus 2009, Mahmudi & Veisi 2020 (syllable structure).

| gold, words sha256 % 5 | n | word acc | PER |
|---|---|---|---|
| WikiPron `ckb_arab_broad` dev, notation only | 774 | 67.3% | 9.6% |
| ... with `tools/collapse_ckb.py` | 774 | 82.9% | 4.1% |
| WikiPron test (2026-12-22, one look), notation only | 198 | 66.2% | 9.8% |
| ... with the fold | 198 | **84.8%** | 3.9% |
| AsoSoft Kurdish-G2P words dev, notation only | 6 939 | 90.5% | 1.3% |
| ... with the fold | 6 939 | 95.0% | 0.7% |
| AsoSoft test (2026-12-22, one look), notation only | 1 646 | 91.1% | 1.3% |
| ... with the fold | 1 646 | **94.4%** | 0.8% |

The WikiPron gold mixes narrow and broad transcribers (`ɾ`/`r`, vowel qualities, initial clusters with and without `ə`). The AsoSoft set
(github.com/AsoSoft/Kurdish-G2P-dataset, frequent words by hand, transliteration mapped to IPA; no licence file: evaluation only)
is the better test. espeak-ng has no Sorani voice.

Known gaps: the short vowel in long clusters across a stem and its endings (نووسنەوە), stress is by rule and unmeasured.

## 2026-12-23: a second word list for the unwritten i

The Wergor word list (github.com/sinaahmadi/wergor, MIT) has the same Sorani text in Arabic letters and in Latin ones, which write the bizroke as `i`. Of its
Arabic word forms 3,974 have a Latin form with the same other letters. They showed three gaps, now rules: -stan after a consonant (`کوردستان` kʊɾdəstˈaːn), the
plural -n before the ending -awa (`دەخوێننەوە` daxweːnənawˈa), and a root with b f x and r after a prefix of the verb (`دەفرۆشێ` dafəɾoːʃˈeː).

| set | before | after |
|---|---|---|
| Wergor, vowels of the word right (forms / running words) | 95.0% / 97.5% | 95.8% / 98.5% |
| WikiPron dev, with the fold | 82.9% | 83.2% |
| WikiPron dev, notation only | 67.3% | 67.4% |

Left: a root cluster after a preverb (`دەرخستم` derxistim, `داخرا` daxira) and the passive of `گوتن` (`گوترا` gutra), where the rules say the opposite.
