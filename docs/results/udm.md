# Udmurt (`udm`)

Rule file `data/rules/udm.rules`. Variety: standard Udmurt, Cyrillic. ы is [ɯ], ӧ [ɘ], э/е [ɛ], soft д т з с н л are
[ɟ c ʑ ɕ ɲ ʎ]; voice assimilation, final stops voiceless; stress on the last syllable except in listed negative pronouns.
Sources: Wikipedia "Udmurt language" (after Winkler 2001), Алатырев and Карпова for the stress (www.philol.msu.ru/~otipl, philology-journal.ru), Wiktionary number list, Chan, Numeral Systems.
Gold: WikiPron has no Udmurt list. The evaluation uses the IPA of the English Wiktionary (kaikki.org extract of 2026-12-22,
CC BY-SA, evaluation only, not in the repository), 1195 words. Most of these transcriptions come from one automatic
template, so the score says how well the file follows that description. `tools/collapse_udm.py` folds two notations of long
consonants and the apical mark of ӝ ӵ. espeak-ng has no Udmurt voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 949 | polyg2p | 93.8% | 1.7% | 99.8% | 0.0% |
| test (one look) | 246 | polyg2p | 91.1% | 2.1% | 100.0% | 0.0% |

The primary stress agrees with 99.7 % of 949 dev words. The suffix -быт takes no stress (арбыт).
The score was not run again after that rule (the list is not at hand).

Known gaps, from Алатырев's grammar outline (§ 13, § 50) and Карпова 2014: the imperative is stressed on the first syllable and is spelled like the
third person (ко́шке "go!", кошке́ "he goes"; ве́ра "say!", вера́ "he says"); a verb after the negative verb is stressed on the first syllable (ум мы́нэ);
pronouns with но- коть- оло- have the stress on the first, the second or the last syllable, by emphasis and region.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
