# Min Nan (`nan`)

Rule file `data/rules/nan.rules`: Taiwanese Hokkien in Pe̍h-ōe-jī (letters of Tâi-lô are accepted). Tones with the Taipei values; inside a hyphenated word every
syllable but the last takes its sandhi tone, with the special rules before `-á` and the neutral tone after `--`. Nasal vowels, unreleased finals, ʔ, syllabic m and ŋ.
Numbers to 100 million in the colloquial series.

Sources: Wikipedia "Pe̍h-ōe-jī", "Taiwanese Hokkien", "Hokkien numerals"; Wiktionary for number words and for the vowel of ian and iat;
駱嘉鵬, 台灣閩南語的連讀變調和語言節奏 (https://taiwanese-corpus.github.io/Loh-TaiGiLongThok/www.kaphing.idv.tw/loh/taigilongthok/taigipiantiau.pdf) for the tones between words.

**Score.** Not measured: the only word list is written in Chinese characters, which this file does not read. Checked by eye on running text.

## Known gaps

* Chinese characters are not read. Between words written apart only two cases are modelled (駱嘉鵬): a personal pronoun that begins a clause (`I beh khì` i˧) and
  kap, kah before another word take the sandhi tone. Not modelled, same source: the neutral tone of a pronoun as object, verbs before their object, prepositions, and the
  high rising first syllable of a tripled adjective.
* Letters of foreign names outside the orthography (d f r v w y z) are dropped.
* One accent only: northern Taiwan ([o], tone 5 to a low tone in sandhi).
