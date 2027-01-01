# Croatian, Serbian, Bosnian (`hr`, `sr`, `bs`; `cnr`, `sr-ME` read as `bs`)

One engine, `src/hr.rs`: spelling rules and a hand-written accent table (`data/hr_stress.txt`). Cyrillic is transliterated first, so
both scripts give the same output. The languages differ in number words, months, abbreviations and units.

## Accuracy: Croatian

Every set was split before anything was read: accented lists by sha256 of the lemma, WikiPron by sha256 of the word, bucket 0 of 5 is
test. Rules and tables were written against dev only; test was scored once, on 2026-12-22, with the final build. Before this change the
language was not implemented. Scripts: `tools/eval_stress.py`, `tools/eval_acc.py`.
The speech set is the stress label of each word in ParlaSpeech 3.0 (for Croatian the first 1.1 GB of the file); four enclitics that carry no
mark are left out of it.

**The hr and sr test rows are not fully unseen.** Speech is split by recording, not by word: 83% of the Croatian and 82% of the Serbian test
word types also occur in dev, so those rows say how the table does on parliament speech, not on new words. Of the 10 727 accented test forms
4 115 (38%, the frequent ones) occur in the speech dev list, whose errors were read. The accuracy on words nobody looked at
was not measured separately; the unweighted accented row, about 82%, is an upper estimate of it.

| set | split, n | polyg2p | espeak-ng |
|---|---|---|---|
| stress, accented Wiktionary forms | dev, 42 842 | 82.0% | 61.2% |
| the same, weighted by word frequency | dev | 95.2% | 84.5% |
| whole word, segments and stress, on the forms WikiPron has | dev, 18 309 | 82.4% | 59.0% |
| segments only, WikiPron: word accuracy (PER) | dev, 21 141 | 98.7% (0.2%) | 97.0% (0.5%) |
| stress, tokens of recorded parliament speech | dev, 3 599 218 | 93.01% | 76.29% |
| stress, accented Wiktionary forms | test, 10 636 | 81.9% | 61.2% |
| the same, weighted by word frequency | test | 96.2% | 89.1% |
| whole word, segments and stress, on the forms WikiPron has | test, 4 559 | 82.3% | 59.0% |
| segments only, WikiPron: word accuracy (PER) | test, 5 301 | 98.5% (0.2%) | 96.6% (0.5%) |
| stress, tokens of recorded parliament speech | test, 897 138 | 92.94% | 76.33% |

## Accuracy: Serbian (Cyrillic input)

| set | split, n | polyg2p | espeak-ng |
|---|---|---|---|
| stress, accented Wiktionary forms | dev, 42 842 | 82.0% | 61.2% |
| the same, weighted by word frequency | dev | 95.2% | 84.5% |
| whole word, segments and stress, on the forms WikiPron has | dev, 17 012 | 82.6% | 58.8% |
| segments only, WikiPron: word accuracy (PER) | dev, 18 864 | 98.9% (0.1%) | 97.1% (0.6%) |
| stress, tokens of recorded parliament speech | dev, 1 591 045 | 94.02% | 79.29% |
| stress, accented Wiktionary forms | test, 10 636 | 81.9% | 61.2% |
| the same, weighted by word frequency | test | 96.2% | 89.1% |
| whole word, segments and stress, on the forms WikiPron has | test, 4 252 | 82.7% | 58.9% |
| segments only, WikiPron: word accuracy (PER) | test, 4 598 | 98.8% (0.2%) | 97.0% (0.6%) |
| stress, tokens of recorded parliament speech | test, 400 626 | 93.98% | 79.32% |

**The WikiPron test rows are not clean**: the segment rules started from an earlier draft of this language that was tuned on 90% of the same
WikiPron file under another split.

The Serbian accented list is the Croatian one in Cyrillic, so its stress numbers are the same by construction; the speech sets are
different recordings. Bosnian shares the rules and has not been scored on its own: Wiktionary has one
list for the three, and the row of Croatian in the [table](../built-in-languages.md#accuracy-and-speed) is that list.

The first-syllable default alone gives 62.2% of the accented dev forms, 77.6% of the Croatian and 80.6% of the Serbian dev tokens; no
rule can pass 96.4% (Croatian) and 97.6% (Serbian) of the dev tokens, because speakers differ on the same word.
Accented forms, WikiPron `hbs_latn_broad` / `hbs_cyrl_broad` and ParlaSpeech are CC BY-SA, used for scoring only.

## Notation

`a ɛ i o u`, `r̩`, `v x ts tʃ tɕ dʒ dʑ ʎ ɲ ŋ`. The stress mark is before the vowel. A long yat (`vrijeme`) is written `ijɛ` with the stress on
`ɛ`; WikiPron writes `je`, which accounts for most remaining segment misses.

## Written forms (2026-12-23; Croatian, Serbian, Bosnian)

- `i dr.` is `i drugi` (Hrvatski pravopis 7.1), but the title before a capital or another title: `Ana i dr. Marić`, `Ana i dr. sc. Marić`.
- `11-godišnji`, `24-satni`, `60-sekundni` are one word with the linking o: `jedanaestogodišnji`, `dvadesetčetverosatni` (Hrvatski pravopis 5.4.1).
- Rulers and world wars: `Luja XVI` `Luja šesnaestog`, `I. svjetskog rata` `prvog svjetskog rata`; `u 3. godini` `trećoj`.
- An ending after a hyphen joins the letter names: `BDP-a` be de pe-a.

## Bosnian (2026-12-23)

- Money: `25,50 KM` is `dvadeset pet maraka i pedeset feninga`, `1 KM` `jedna marka`, `2 KM` `dvije marke` (names: Unicode CLDR `bs.xml`, bs.wikipedia "Konvertibilna
  marka"); `€` is `euro` / `eura` and `%` `posto`: 14 articles of bs.wikipedia have eura 31 times and evra 3 times, posto 10 times and odsto once.
- `BiH`, `FBiH`, Cyrillic `БиХ`: be i ha.
- Montenegrin `с́ з́` (letter and acute) are `ś ź`.

## Known limits

- Pitch accent and vowel length are not written.
- A preposition takes the voice of the next word (`iz kuće` is kˈutɕɛ, `s bratom` z brˈatom; 2026-12-25). Other voicing across words (`muž pije`) is left as spelled.
- An ordinal takes its gender from the ending of the next noun; an unlisted noun can get the wrong ending.

## 2026-12-23

- `SAD`, `SAD-a` are said by letters (pravopis.hr, Pokrate; the same for Bosnian and Serbian, `НСА` too). `24-časovni` is one word with the linking o.

## 2026-12-23: faults of the text pass

1 and 2 agree with the noun (jedna knjiga, dvije žene; sr dve) by `data/num_gender.tsv`, 1 also with a feminine accusative (za jednu minutu, `data/one_forms.tsv`); gđa, gđica, `g.` before a name. Nouns that the list does not have leave 1 and 2 as they are; euro (sr evro) is masculine.

1 and 21 before the genitive in -a of a masculine noun are `jednog` (`vidio sam jednog studenta`; `data/counted_case.tsv`, from Tatoeba).

## 2026-12-26: English names and loans

- `data/english_loans.txt` (563 words written by hand: names, computers, music, food, sport) keep their English sounds, with the endings of the language: `Michelle` miʃˈɛl, `Jacksona`; not `time`, `make`. A word that is also a word of the
  language is left out.

## 2027-01-01: words, short forms and loans

- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).

WikiPron, development words (21,175; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 98.7% | 98.7% |
| now | 98.7% | 98.7% |

## 2027-01-01: d before s, š, c, č, ć

In Croatian `d` before `s š c č ć` is `t` although the spelling keeps it: *predstava* `prˈɛtstava`, *kanadski*, *podcijeniti*. Source: Hrvatski pravopis 3.2.1
(<https://pravopis.hr/pravilo/jednacenje-po-zvucnosti/6/>): the assimilation "provodi se u izgovoru, ali se ne zapisuje". Serbian and Bosnian keep the `d`.
WikiPron writes what is spelled (`d`) in these words, so the development score falls although the reading is the one of the standard: all 20,758
development words 86.0% -> 85.6%, by frequency 98.9% -> 98.8%.
