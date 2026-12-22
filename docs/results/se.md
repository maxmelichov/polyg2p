# Northern Sámi (`se`)

Rule file `data/rules/se.rules`. Variety: Western Finnmark (Kautokeino): ŋ and nj are one [ɲ] except before k/g, final `-t`
is [ht], b d g are voiceless outside overlong geminates. Notation: length `ː` marks the third quantity (`rːt`) and long
vowels, diphthongs are written without a mark, ˈ on the first syllable, ˌ on later odd ones.
Sources: Wikipedia "Northern Sámi" (after Sammallahti, Svonni, Baal/Odden/Rice), CLDR rbnf for the numbers.

| set (WikiPron `sme_latn_broad`) | n | word acc | PER |
|---|---|---|---|
| dev | 3259 | 88.5 % | 1.8 % |
| test (one look, 2026-12-22) | 866 | 87.0 % | 2.3 % |

espeak-ng has no Northern Sámi voice. No collapse pairs are used: broad and language scores are the same.

Known gaps: the third quantity of ll rr nn mm ss vv (manˈnat / mannen) and the long vowel from diphthong simplification are
not written; the file guesses them. Compounds are not split, so a second stem gets its quantities from its position.
