# Northern Sámi (`se`)

Rule file `data/rules/se.rules`. Variety: Western Finnmark (Kautokeino): ŋ and nj are one [ɲ] except before k/g, final `-t`
is [ht], b d g are voiceless outside overlong geminates. Notation: length `ː` marks the third quantity (`rːt`) and long
vowels, diphthongs are written without a mark, ˈ on the first syllable, ˌ on later odd ones.
Sources: Wikipedia "Northern Sámi" (which follows Sammallahti in part), CLDR rbnf for the numbers.

| set (WikiPron `sme_latn_broad`) | n | word acc | PER |
|---|---|---|---|
| dev | 3259 | 89.0 % | 1.7 % |
| test (one look, 2026-12-22) | 866 | 87.0 % | 2.3 % |

espeak-ng has no Northern Sámi voice. No collapse pairs are used: broad and language scores are the same.

Known gaps: the third quantity of ll rr nn mm ss vv (manˈnat / mannen) and the long vowel from diphthong simplification are
not written; the file guesses them. Compounds are not split, so a second stem gets its quantities from its position.

**2026-12-23.** Development figures in two parts: the errors were read in the first two thirds only (read / not read), but both parts were scored while the rules were tuned, so neither is an unseen figure. 88.6% / 88.4% to 89.2% / 88.6%. Of the 248 wrong words read, 216 differ only in length, which the spelling does not show. Added, regular in the word list: `d` of -iide is [t]; loanwords
in -tehta, -tehka, -tiiva keep [tʰ] and a long e.
