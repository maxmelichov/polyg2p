# Icelandic (`is`, also `isl`, `ice`)

Rule file `data/rules/is.rules`. Standard (southern) pronunciation: unaspirated stops inside a word, preaspiration,
voiceless sonorants, `hv` as `kʰv`, `ll` / `nn` as `tl` / `tn` where they are, vowel length by syllable structure,
stress on the first syllable, secondary stress on later members of a compound.

Notation: `p t c k` are the voiceless unaspirated stops (espeak-ng writes `b d ɟ ɡ`), `ʰ` aspiration, `h` before a stop
preaspiration, `l̥ m̥ n̥ ŋ̥ r̥` voiceless, `øy` for *au*.

## Sources

* Eiríkur Rögnvaldsson, *A Short Overview of the Icelandic Sound System* (SÍM 2020, CC BY 4.0): the letter to sound
  rules and the simplification of clusters.
* *Icelandic Pronunciation Dictionary for Language Technology* (Grammatek / SÍM, CC BY 4.0,
  https://github.com/grammatek/iceprondict, 65 000 rows): the second benchmark; the lists of compound members in the
  rule file are counted from its **dev** words only. `tools/is_dict.py` writes it as a gold file.
* Number words: Unicode CLDR.

## Accuracy (2026-12-22)

Test = the words with sha256 % 5 = 0, scored once after the file was finished. `broad` folds notation marks only, `lang`
also the transcriber differences of `tools/collapse_is.py` (consonant length, final devoicing, length after the first
syllable, `xs` / `ks`, devoicing of r and ŋ before a voiceless consonant).

| gold | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| WikiPron `isl_latn_broad`, dev | 8 120 | 73.2% / 5.4% | 85.6% / 2.7% |
| WikiPron `isl_latn_broad`, **test** | 1 973 | 74.9% / 5.0% | **86.2% / 2.6%** |
| pronunciation dictionary, dev | 35 881 | 51.1% / 7.2% | 88.3% / 1.6% |
| pronunciation dictionary, **test** | 8 767 | 50.7% / 7.2% | **88.3% / 1.6%** |

espeak-ng `is` on the same test words: 4.0% / 41.9% and 1.9% / 41.5%. Those numbers are notation more than quality. With
its symbols converted to the ones used here (`b d ɡ` to `p t k`, `p t k` to `pʰ tʰ kʰ`, `#` to the voiceless ring, the
inserted `ə` dropped) espeak reaches 64.4% / 6.8% and 55.3% / 7.2% on the two dev sets: the fair comparison.

The low `broad` score on the dictionary comes from consonant length and the length of unstressed vowels, which the
dictionary leaves out on purpose. About 50 raw rows of the dictionary, test words among them, were on the screen when its
format was inspected, before the split was made; no rule was written from them.

## Known gaps

* Compounds whose members are not in the lists: the aspiration (`ullarpeysa`), the length and `f` / `v` go wrong.
* Loans outside the list: `g` as `k` between vowels, aspirated stops inside a word (`Nepal`), `ll` as `l`.
* `kaffibolli` "cup" [tl] and `bolla` "bun" [l] share forms.
* Regional variants (northern aspiration, *hv* as `xʷ`) are not modelled.

## 2026-12-23

* 1100 to 1999 count the hundreds: 1995 *nítján hundruð níutíu og fimm*, before *þúsund níu hundruð ...* (Unicode CLDR, `%spellout-numbering-year`). A count
  such as 1500 gets the same words.
* *ð* stays between *r* and *l*: *verðlaun* `vɛrðløyːn`, *harðlega* (was `vɛrtløyːn`); it is lost only in *rðn* (*harðna*).
* *-frjáls* starts a member of a compound: *tollfrjáls* with `f`, not `v`.
* *o.fl.* is *og fleira* (Icelandic Wikipedia "Skammstöfun").

### The pronunciation dictionary once more (CC BY 4.0: "License: Creative Commons Attribution 4.0 International", its README)

Causes of 2,200 misread development words, by the one change of the spelling that repairs them: a boundary inside the word that the lists do
not know (*kjalarnes·laug*: `rtl` / `rl`, `f` / `v`, vowel length) 1,263; an aspirated stop, after a boundary or in a loan (*allsherjar·tákn, ítalskur*)
305; `ll` as `l` in loans and pet names or as `tl` in *bolli* 267; `k` for the *g* of loans (*sígaretta*) 216; others 150.

* New rules: *n* of a first member of one syllable is `ŋ ɲ` before the *k g* of the next (*einkenni* `eiɲcʰɛnːɪ`, *vinkona* `vɪŋkʰɔːna`); the vowel before
  *nk, ng, gn* keeps its quality when the stop falls (*punktur* `pʰun̥tʏr`, *lygnt* `liŋ̥t`); *xl xn* are `kstl kstn` (*öxl, vaxnir*) like *sl sn*; *f* before
  *h* of a compound is `f` (*afhenda*); *-gísk-* has `c` (*lógískur*); more second members in *t k p f g*; *mis-, úr-, inn-* are members.
* The dictionary words that the rules still misread are listed as respellings that give its transcription (2,518 words, `tools/is_respell.py`):
  development words only, so the test words are still unseen. Which respelling gives a transcription is found by trying; that the boundary or sign it
  puts in is the true reason is a guess. Differences of vowel length alone are left as they are.

Development figures: all rows, the third that was not looked at too, were scored with every version. The test words were not scored again.

| gold (`lang`), development words | before | rules only | with the list |
|---|---|---|---|
| dictionary, looked at (23,790) | 88.3% | 88.9% | 96.0% ¹ |
| dictionary, not looked at (12,091) | 88.5% | 89.0% | 96.0% ¹ |
| WikiPron, looked at (5,398) | 85.3% | 85.3% | 86.3% |
| WikiPron, not looked at (2,722) | 86.3% | 86.4% | 87.5% |

¹ The list is made from these words: that they come out right says nothing about others. The rows of WikiPron and the column *rules only* do.
