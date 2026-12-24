# Oromo (`om`)

Rules only (`src/om.rs`). **Accuracy** against Wiktionary: see the end. espeak-ng has an `om` voice, so the
output was compared with it by eye on 14 frequent words (`tools/espeak_words.py`-style probe): the stress position and length
agree on all 14; the differences are deliberate notation: ejectives `x q c ph` are `tʼ kʼ tʃʼ pʼ` (espeak writes `` t` k` ``), `dh` is `ɗ`
(espeak `ð`; the retroflex implosive `ᶑ` is written `ɗ` here), `j` `dʒ`, and no secondary stress marks.

Rules from the Wikipedia article "Oromo language" (CC BY-SA, documentation only): doubled vowel long (`aa` `aː`), doubled
consonant long (`kk` `kː`), doubled digraph long, `ch sh ny` `tʃ ʃ ɲ`, `'` `ʔ` between vowels. Stress: penultimate syllable, or the last
when it is long and the penult short. Pitch accent is not written and not predicted. Numbers: `cardinal` reads 0 to 999,999,999 as juxtaposed words (`kudha tokko`, `digdamii tokko`, `dhibba lama`, `kuma shan`, `miliyoona`), larger numbers digit by digit. The tens and the ordinals follow the two sources named in the last section; the hundreds, thousands and `miliyoona` have not been checked against a source or a speaker.

## 2026-12-22: first measured

Gold: the English Wiktionary's Oromo entries (CC BY-SA, evaluation only), `tools/africa_eval.py om --length`, split by
`sha256(word) % 5`. Vowel and consonant length count; tone, stress and the lax vowels `ɪ ʊ ɐ` do not.

| set | before | after |
|---|---|---|
| dev, 409 words | 97.07%, PER 0.45% | 98.04%, PER 0.30% |
| test, 110 words, scored once | 95.45%, PER 1.07% | 96.36%, PER 0.94% |

New: hudhaa after a consonant is `ʔ` (`cir'achaa`), a digraph doubled by its first letter is long (`qopphaa'uu` `pʼː`). Clock times, `-5`, `5–10 kg`, thousands and units (`5 km`, `120 km/h`) are read; so are
the abbreviations `ykn kkf fkn lakk. Dr.`.

## 2026-12-23: sources in the language itself

A ten before a unit ends in `-ii` (`digdamii tokko`, `afurtamii sadii`), `lama` is `lamaa` before `fi`: Barnoota Afaan Oromoo (oromiaacademy.wordpress.com) and Wikibooks "Afaan Oromo", chapter 1, which
also has the ordinals now read from `1ffaa 2ffaa 3ffaa` (tokkoffaa, lammaffaa, sadaffaa). Before, the tens were read digdama tokko.
