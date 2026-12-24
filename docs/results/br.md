# Breton (`br`, also `bre`)

Rule file `data/rules/br.rules`, status *indicative*: the gold mixes dialects without labels.

## Variety and notation

The unified spelling (peurunvan) read with the KLT standard (Leon, Treger, Kernev): stress on the second-last syllable, a stressed
vowel long before one voiced consonant or *l n r* and short before *p t k s ch f m* and double consonants, final *b d g z zh j*
voiceless, *zh* = `z`. Numbers: units before tens (*unan ha tri ugent*, 61).

Source: Wikipedia "Breton language" (phonology, table of letters and dialects).

## Accuracy (2026-12-22), WikiPron `bre_latn_broad`

Test = words with sha256 % 5 = 0, scored once. `lang` folds notation (`tools/collapse_br.py`).

| set | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 631 | 29.0% / 22.7% | 68.0% / 7.3% |
| **test** | 173 | 30.6% / 22.1% | **70.5% / 6.5%** |

## Changed after the test look (2026-12-22)

From sentences that were read, not from test items: 60 and 80 said alone have no *ha*; *oue* and a vowel after initial *y* are long
before one voiced consonant; *ou* is `w` after a vowel only after *a e o*; the article and other small words have their own entries.
Dev 68.0 → 68.5%. Test was not scored again.

## 2026-12-23

After *r l n z* a final *v* is a vowel of its own (*anv* `ɑːnɔ`, *marv* `mɑːrɔ`); *z* is silent in *nevez, bemdez, karantez, gwirionez, gwez, bleiz, moneiz, bezañ, kouezhañ, dezhañ*. Source: Wikipedia
"Breton language", notes 15 and 16 to the table of letters; Breton Wikipedia "Kerneveg" (*z* from an old `ð` is not said). Development 68.5% → 68.9%; the third that was not looked at stays at 67.5%. Left: *où* as `u` or `ɔu`, `eː` or `ɛ`, and vowel length, which differ from entry to entry.
