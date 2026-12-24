# Macedonian (`mk`)

Rules only (`src/mk.rs`), with a hand-written list of loan suffixes and loans that keep their own stress (`data/mk_stress.txt`).

## Accuracy

Every set was split before anything was read: accented lists by sha256 of the lemma, WikiPron by sha256 of the word, bucket 0 of 5 is
test. Rules and tables were written against dev only; test was scored once, on 2026-12-22, with the final build. Before this change the
language was not implemented. Scripts: `tools/eval_stress.py`, `tools/eval_acc.py`.

| set | split, n | polyg2p | espeak-ng |
|---|---|---|---|
| stress, accented Wiktionary forms | dev, 2 306 | 67.0% | 40.5% |
| the same, weighted by word frequency | dev | 98.7% | 80.6% |
| whole word, segments and stress, on the forms WikiPron has | dev, 1 633 | 66.9% | 35.8% |
| segments only, WikiPron: word accuracy (PER) | dev, 50 354 | 99.8% (0.0%) | 94.5% (0.8%) |
| stress, accented Wiktionary forms | test, 599 | 58.6% | 40.9% |
| the same, weighted by word frequency | test | 68.3% | 64.0% |
| whole word, segments and stress, on the forms WikiPron has | test, 415 | 56.4% | 34.7% |
| segments only, WikiPron: word accuracy (PER) | test, 12 507 | 99.7% (0.1%) | 95.0% (0.7%) |

**The stress rows hold only words Wiktionary marks as irregular** (loans, -јќи adverbs). A regular word, stressed on the third syllable
from the end, is not marked there, so these rows measure the exceptions. Accuracy on running text was not measured.
**The frequency-weighted dev number is tuned**: frequent loans were listed by hand from dev errors. On test, where none was looked at, about
four irregular words in ten get the wrong syllable. The short loan suffixes were narrowed on dev so that they do not move native words
(`голема`, `награда`, `разбира`); others of that kind may remain, and the rows above cannot show them.
WikiPron `mkd_cyrl_narrow` and the marked forms are Wiktionary data (CC BY-SA), used for scoring only.

## Notation

`a e i o u`, `ə` for the apostrophe, `r̩`, `ɫ/l`, `ʎ ɲ ɟ c dz dʒ ŋ ɱ`.

## Acronyms and Roman numerals (2026-12-23)

- A consonant is named with a schwa (`МПЦ` mə pə tsə, `ДДВ`, `ОН` o nə); `СССР` ɛs ɛs ɛs ɛr and `МТ` ɛm tɛ keep full names
  (Wikipedia, *Macedonian phonology*).
- `Луј XVI`, `II светска војна` are read as ordinals.

## Known limits

- Loans that keep a foreign stress and are not covered by a listed suffix get the regular syllable.
- Accentual units of two words (`не знам`, `што правиш`) are not joined.

## Compounds with digits

`11-годишната` is one word, единаесетгодишната, stressed as one; also -дневен, -часовен, -месечен, -минутен, -метров, -процентен. 2 is left as it was. Source: the one-word
spelling in https://mk.wikipedia.org/wiki/Триесетгодишна_војна; the other numbers and adjectives follow it, no rule was found.

## 2026-12-23: faults of the text pass

1 and 2 agree with the noun (две книги) by `data/num_gender.tsv` (nouns that the text shows with an article; before any other word, a month too, the number stays as it is). ч. after a time is часот. Open: a number before век is read as a cardinal. Units, money and signs take the gender of the table they come from (еден километар, едно евро, две евра).
