# Tatar (`tt`, Latin script `tt-latn`)

Rule files `data/rules/tt.rules` (Cyrillic) and `data/rules/tt-latn.rules` (Zamanälif, 2012). Literary Tatar, Central dialect:
ч җ = `ɕ ʑ`, reduced ы е о ө = `ɤ e o ɵ`. The Cyrillic file works out what the spelling leaves open: `q ʁ` against `k ɡ`, hard
letters before a soft syllable (гамәл `ʁæmæl`), the front or back е ю я, `w` against `v`, the hamza, rounding after о ө (соры
`soro`), stress before the question particle, -ча, and the negation.

There is no WikiPron list. The only reference is Wiktionary (Wiktextract), about 65 Cyrillic words from many hands with mixed
notation; status `indicative`. 2026-12-22:

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER | espeak-ng `tt` lang acc / PER |
|---|---|---|---|---|
| dev | 51 | 33.3% / 25.2% | 78.4% / 6.3% | not measured |
| test | 11 | 9.1% / 37.7% | 27.3% / 14.7% | 27.3% / 20.6% |

Eleven words decide nothing; the number is published because it was the one look at the test part. The 700 most frequent words
of the Tatoeba sentences were read through by hand on 2026-12-22.

Known gaps: в in unmarked words (авыз `w` by rule, some loans wrong), Russian loans in general, vowel elision.
The Latin file was compared with the 11 Latin-script dev entries of the same source: 36.4% / 16.7% PER, no fold (the entries write
affricates `dʒ tʃ` where the literary norm has `ʑ ɕ`); its test part has two words and was not run.

Changed 2026-12-22 after the test score, for a defect seen in running text: к before a second consonant at the start of a word (only in Russian
loans: класс, кран) is [k], not [q]; dev unchanged.

Numbers: UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy), the Wiktionary translations of the English number
words and Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Tatar".

## 2026-12-23: Russian loans, егерме

- `егерме` "twenty" is jeɡermˈe (its -ме was taken for the question particle, so 21 to 29 were wrong too).
- A Russian loan keeps its Russian vowels: `концерт` kɑnʦˈert, `Совет` sɑvˈet (it was `qɵnʦˈɵrt`), with k ɡ for к г outside the Tatar endings, and a palatal lʲ for ль. Berta (1998, in
  en.wikipedia.org/wiki/Tatar_language) lists [ɨ ɛ ɔ ä] as the vowels of Russian loans; that unstressed о е are а и and that -ика keeps its stress is taken from the Russian reading, as in
  [ba](ba.md), where the reference confirms it; the Tatar list has one such word (`Оренбург` [arinˈbur]). The signs of a loan are those of `ba`, without к г х before о (`Башкорт`, `гомер`).
- ъ before е я ю only separates: `кулъяулык` quljɑwlˈɤq; и after ц is ɤ.

Wiktionary list of today, 54 development words in Cyrillic: 66.7% before on the 33 seen, 72.7% after; 90.5% before and after on the 21 unseen. It decides nothing.
