# Ossetian, Iron (`os`)

Rule file `data/rules/os.rules`. Variety: Iron, the literary standard, with the sibilants of North Ossetia: с з `ʃ ʒ`
(`s z` in the south); ц дз stay `ts dz` (many northern speakers say `s z`). ӕ is `ɐ`, ы `ɘ`; ejectives къ `kʼ` ..., хъ `q`,
гъ `ʁ`; у is `w` next to a vowel and labialises a back consonant (куы `kʷɘ`). ӕ is read from both code points
(U+04D5 and the Latin U+00E6).

Stress is not in the spelling. Rule given in Wikipedia: the first syllable, or the second when the first has ӕ or ы. Proper names have it on the second syllable (Таказов
2012, in Russian Wikipedia): a word with a capital inside a sentence is read so. Russian loans are not recognised, and the single stress of a phrase is only approximated by leaving
the possessives and ӕмӕ unstressed.

Sources: Wikipedia "Ossetian language" (after Abaev and Akhvlediani); numerals (decimal system): Wikipedia "Ossetian language", Russian Wikipedia "Осетинский язык", Intercontinental Dictionary Series (ids.clld.org, CC BY 4.0) (zero).

WikiPron `oss_cyrl_broad`, split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice. The gold is very small:
the test has 16 words, so read it with the dev line.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 77 | 76.6% | 14.5% | 92.2% | 4.1% |
| **test** | 16 | **68.8%** | 11.9% | **93.8%** | 3.4% |

The lang score folds the northern and southern sibilants, aspiration (`pʰ`~`p`) and the notation of long consonants (`pp`~`pː`).

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
