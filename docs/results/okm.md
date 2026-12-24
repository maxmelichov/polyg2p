# Middle Korean (`okm`)

Rule file for the Hangul of the 15th century, with the lost letters ᆞ ㅿ ㅸ ㆁ ㆆ and the initial clusters (`ᄡᆞᆯ` psʌl).
Read from [Middle Korean](https://en.wikipedia.org/wiki/Middle_Korean) and Wiktionary's [entry guidelines](https://en.wiktionary.org/wiki/Wiktionary:Middle_Korean_entry_guidelines). The transcription is phonemic (k t p
between vowels are not written voiced, ㄹ is l). The side dots 〮 〯 are read as high and rising tone when the text has them.
Numbers are the Sino-Korean ones, with the 1527 readings on Wiktionary's pages 一 to 十, 百, 千, 萬, 億; zero is read in modern Korean (our choice).

Gold: WikiPron `okm_hang_broad` and the kaikki.org extract (551 words). Its headwords have no side dots but its
transcriptions have the tones, so the broad score mostly counts missing tones; `tools/collapse_okm.py` drops the tones and the
allophones of the narrow entries.

| 2026-12-22 | dev (449) | test (102) |
|---|---|---|
| broad, word accuracy / PER | 43.4% / 21.2% | 38.2% / 24.0% |
| tones and allophones not scored | 94.2% / 2.0% | 96.1% / 2.7% |

Not read: the tone of undotted text, the ɣ of a morpheme boundary after a vowel, assimilations across syllables.

The test part was scored once, at commit 9db4648. Changed since: the word for zero removed and the header; dev is the same. espeak-ng has no voice for it.
