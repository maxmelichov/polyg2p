# Kalmyk (`xal`)

Rule file `data/rules/xal.rules`: standard Kalmyk in Cyrillic. The reduced vowel `ə` is not written; the file inserts it from the syllable
structure, right to left (арслң `arsləŋk`, хальмг `χalʲmək`), and after final obstruents (келх `kelʲχə`). It also writes `lʲ` in front
words, assimilates voice, and stresses the last syllable, as the descriptions say.

Gold: WikiPron `xal_cyrl_broad` (CC BY-SA, evaluation only), 2026-12-22. espeak-ng has no voice.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 262 | 85.1% / 4.5% | 89.3% / 3.1% |
| test | 56 | 78.6% / 6.5% | 85.7% / 3.6% |

Known gaps: whether a CVC word ends in `ə` (сар `sarə`, гер `ɡer`) is lexical; ten frequent words are listed, the rest take the
more common shape of their last consonant. Vowels that are long in speech but written single (оютн) are short here. Russian loans follow
the Kalmyk rules. No word for the decimal separator was found, so 3,5 is read as two numbers. The ordinals above ten need a native check.
