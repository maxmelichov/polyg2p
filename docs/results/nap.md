# Neapolitan (`nap`)

Status: indicative. Rule file `data/rules/nap.rules`: the speech of the city in the literary spelling. Final and other unstressed e, o, a, i, u
after the stress are `ə`, unstressed o before it is `u`; stops are voiced after a nasal (*quanto* `kwˈandə`), s before p f c g b v m is `ʃ ʒ`,
single d is `ɾ`, infinitives lose *-re*, *ie uo* are `je wo`, long consonants `Cː`.

Letter values written from general knowledge; final ə, s as ʃ before consonants other than dentals and ʒ before voiced ones are in Italian Wikipedia "Dialetto napoletano"; checked against the dev part of nap_latn_broad and
nap_latn_narrow.

Numbers: UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy) and Chan's "Numeral Systems of the World's
Languages" (Numeralbank copy), "Neapolitan".

## Score (WikiPron `nap_latn_broad` + `narrow`; espeak-ng has no Neapolitan voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 409 | 28.6% / 27.0% | 75.3% / 5.4% |
| test (once, 2026-12-22) | 108 | 30.6% / 27.7% | 67.6% / 8.4% |

The gold is small, by many hands and partly from other Campanian towns; the same word has `d ð ɾ r`, the final vowel is ə, ɐ, ă or a full vowel.
`tools/collapse_nap.py` folds that notation and the automatic length of stressed vowels.

## Known gaps

* The quality of stressed e and o (*pesce, sette, poco*) follows a few contexts.
* Doubling after *a, e, cu, pe, nun* across words is not written. Stress off the penult needs the accent outside *-ere, -era, -eca, -ene*.

## 2026-12-23

* *i* is stressed in words of the type *mio, zio, Dio, via*; *uo* at the start of a word is wo (*uocchie*), and *ie uo* carry the stress only before a consonant (*lengue*).
* The verbs *avere, vedere, sapere, potere, volere, parere, valere, tenere, cadere, godere, dovere* are read with final stress and without *-re* (*vulé*); *scire, dire, fare, dare, stare* lose *-re* too. *mugliera*, *zoccola*.
* Fold: cch before i as `cc` or `kkj` (*cchiù, uocchio, viecchio*): 74.6% without it, 75.3% with it. Which of the two is written is not scored; the length is.
* Development words, two thirds looked at: lang 71.4 -> 74.8%; the third kept apart: 74.1 -> 76.2%.
* Left: voicing after a nasal is not written by a third of the transcriptions; closed or open e, o; e before the stress is ə or e in the list without a visible rule.
