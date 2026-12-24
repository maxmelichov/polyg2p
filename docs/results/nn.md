# Norwegian Nynorsk (`nn`)

Rule file `data/rules/nn.rules`. Variety: Nynorsk read with the East Norwegian sound system, notation as in Bokmål
(`nb`): `ˈ` before the vowel, `ː` on vowels only, `ʈ ɖ ɳ ɭ ʂ` for r + dental, the two tone accents not marked.
Most words are read by the Bokmål list and letter model, see the entry of 2026-12-23. Letter values checked against the dev part of nno_latn_broad, Wikipedia in Nynorsk "Norsk fonologi" and Wiktionary "Appendix:Norwegian Nynorsk pronunciation". Number words from
CLDR (Unicode licence). `[words]` holds about 480 frequent words the rules misread, with the readings of
NB Uttale (Språkbanken, National Library of Norway, CC0), for words that Nynorsk and Bokmål spell alike.

Development measure on running text (Tatoeba and Wikipedia, words that are also in NB Uttale, which is the source of
the word list, so this is not a held-out score): 81.0% of the tokens read exactly as NB Uttale does.

Numbers: Unicode CLDR (common/rbnf/nn.xml); milliardar as in the FLORES-200 sentences.

## Accuracy

Gold: WikiPron `nno_latn_broad`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 3074 | 24.7% | 29.7% | 61.1% | 10.9% |
| test (scored once) | 755 | 26.9% | 28.9% | 62.9% | 10.5% |

## Known gaps

* Status: indicative. The gold mixes dialects (Trøndelag, the west, the east) and transcribers; many of its words have
  readings nobody would use when reading Nynorsk aloud.
* Vowel length and stress inside compounds are guessed from the letters.
* Long o as [uː] or [oː], short o as [ɔ] or [ʊ], and stress in loans outside the listed endings are lexical.

## 2026-12-23

- `New York` is `njˈʉː jˈɔrk` (Store norske leksikon, New York).
- `ò` is read as å (kòs, fòr), no longer as o.
- `[words]` has 242 more frequent words (loans such as `museum`, `religion`, `private`, and compounds such as `grunnlag`, `sjukehus`), as the Bokmål reader gives them (word list and
  letter model made from NB Uttale, CC0; forms that are only Nynorsk are read by that model). Twelve were taken out again on 2026-12-24: wrong ones, which `lexicon = nb` or the rules read (`samanhengande`,
  `vitskaplege`), and those for sl [ʃl] (`slik`, `slag`), which the list reads. `avdelinga`, `openbert` and `utanom` have a reading made after `avdeling`, `openberr` and Bokmål `utenom`. They are words of the Nynorsk Wikipedia that are also forms of Nynorsk lexemes in Wikidata and that the rules read with other stress, length or o. Development part 24.7% / 29.7%
  broad and 61.0% / 10.9% lang before, 24.8% / 29.7% and 61.4% / 10.8% after; on the third of the words that was not looked at 60.7% before, 61.1% after (lang).
- `lexicon = nb`: words are read by the Bokmål word list and letter model (`nb`, from NB Uttale, CC0), except those of `[words]`, `[clitics]` and `[own]`, which the rules of this file read. `[own]` has spellings
  of Nynorsk (gj kj tj, g before e i y, -ja -je -eg -kka -ande -ast, ò ó ô, `hovud`). The gain is the stress and length of compounds (`arbeidstid`, `samfunn`) and of loans (`interessene`, `litterært`).
- 2026-12-24: `[own]` also has what Bokmål reads otherwise: `et` "eats" (there the article), `de` "you", `or`, `vidare`, `stoda`, `halde held`, `eld`, `stad`, `endar`, `hjarte`, `køyre` (there with k), -nad (d silent),
  `høg-` (there as `høy-` in `høgnorsk`, `høgfjellet`), `Noregs`, -legaste. sl- at the start of a word is [ʃl], as in 13 of the 20 readings that the development part has for such words.

| development part, 3,074 words, word accuracy (lang) | |
|---|---|
| rules only (also without the data files of `nb`) | 61.6% |
| with the Bokmål list and letter model | 68.5% |
| and the words added to `[own]` | **68.8%** |

  All of this is development data, also what earlier versions of this page called words "not looked at": every variant was scored on them.
- Tried and not taken: the Bokmål reading only for words that are in NB Uttale (656,000 words), the rules for all others: 68.0%. That lexicon has most Nynorsk spellings too (`halde`, `ikkje`, `fråsegna`), and most words that
  it does not have are names and compounds (`Trøndelag`, `bustadsområdet`), which the letter model reads better than the rules. The irregular words of the list alone (56,000): 62.7%.
- Read by eye: the 300 most frequent words of a Nynorsk text (Declaration of Human Rights and articles of the Nynorsk Wikipedia). `held`, `vidare`, `de` and `skilnad` changed. Open: the d of `gode`, `forbode`, `austsida` is
  silent, as in the Bokmål model; compounds with -nad and `høg-` lose the second stress (`busetnad`, `høgfjellet`).
