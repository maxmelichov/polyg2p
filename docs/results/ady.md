# Adyghe / West Circassian (`ady`)

Rule file `data/rules/ady.rules`, no word list. Variety: the literary standard (Temirgoy, Adygea), Cyrillic. The letters
of the Black Sea dialects (гь кь кӏь сӏ, ɡʲ kʲ kʲʼ sʼ) are read too.

Notation: э `a`, а `aː`, ы `ə`; ejectives `ʼ`, labialised consonants `ʷ` (`kʷʼ`); шъу жъу `ʂʷ ʐʷ`; л `l`.
у о е и are glide + vowel at the start of a syllable (унэ `wəna`) and vowel + glide after a consonant (делэ `dajla`); in
Russian loans they are plain vowels (республикэ `respublika`). ы is not written after у, й and labialised consonants: the
rules supply it (куу `kʷəwə`), except at the end of a longer word (гъогу `ʁʷaɡʷ`).
The palochka may be typed Ӏ ӏ I l i і 1 |.

Stress is not written. The file stresses a closed last syllable, else the last but one. In the 18 stress-marked words of
the Wikipedia grammar article this holds for all 10 closed ones and for 3 of 8 open ones: words like мэзэ́, ары́ are wrong.

Sources: Wikipedia "Adyghe phonology", "Adyghe alphabet", "Adyghe grammar"; Applebaum & Gordon 2013 (BLS 37); Moroz 2019
(Voprosy Jazykoznanija 2); numerals: Wikipedia "Adyghe grammar", Russian Wikipedia "Адыгейский язык", миллион from the Adyghe
Wikipedia. No source was found for a word for 1,000,000,000: from there on the digits are read.

WikiPron `ady_cyrl_narrow`, split by sha256(word) % 5; test scored once, 2026-12-22. espeak-ng has no Adyghe voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 4007 | 72.9% | 6.3% | 78.8% | 4.9% |
| **test** | 1021 | **75.0%** | 5.6% | **79.6%** | 4.4% |

What is left on dev is mostly the gold: missing ejective marks (кӏ as `tʃ`, 99 times), Shapsug and Bzhedug entries,
transcriptions of another verb form, and the unwritten ə inside clusters (`wə`~`w`, `ʂʷət`~`ʂʷt`), which the editors
write both ways. The lang score does not tell чъу of the southern dialects as `tɕʷ` (ours) from `tʃʷ` (the list): 78.7% without that pair, 78.8% with it (5 words). The letters were counted again on 2026-12-23 (two thirds of dev): each has the reading that most entries give it or one of equals, and the
rest is split (чӏ `tʃ` 16, `tʃʼ` 13, `tʂʼ` 16 times; кӏ without the ejective mark in 68 of 270). No further rule was found. The gold has no stress marks, so stress is not measured there.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
