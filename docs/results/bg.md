# Bulgarian (`bg`)

Rules (`src/bg.rs`) and a hand-written accent table (`data/bg_stress.txt`). No lexicon, no model.

## Accuracy

Every set was split before anything was read: accented lists by sha256 of the lemma, WikiPron by sha256 of the word, bucket 0 of 5 is
test. Rules and tables were written against dev only; test was scored once, on 2026-12-22, with the final build. Before this change the
language was not implemented. Scripts: `tools/eval_stress.py`, `tools/eval_acc.py`.

| set | split, n | polyg2p | espeak-ng |
|---|---|---|---|
| stress, accented Wiktionary forms | dev, 145 438 | 82.5% | 39.7% |
| the same, weighted by word frequency | dev | 95.9% | 63.3% |
| whole word, segments and stress, on the forms WikiPron has | dev, 34 321 | 80.7% | 39.5% |
| segments only, WikiPron: word accuracy (PER) | dev, 36 898 | 84.0% (2.3%) | 52.9% (7.9%) |
| stress, accented Wiktionary forms | test, 37 182 | 82.2% | 39.6% |
| the same, weighted by word frequency | test | 83.7% | 59.5% |
| whole word, segments and stress, on the forms WikiPron has | test, 9 140 | 79.0% | 39.3% |
| segments only, WikiPron: word accuracy (PER) | test, 9 216 | 83.3% (2.4%) | 52.8% (7.9%) |

**The WikiPron test rows are not clean**: the segment rules started from an earlier draft of this language that was tuned on 90% of the same
WikiPron file under another split.

**The frequency-weighted dev number is tuned, the test one is not.** The table lists frequent stems by hand, and they were chosen by reading
dev errors; on lemmas nobody looked at, frequent words do no better than rare ones (test row). The honest stress accuracy on a word the
table does not list is about 82 to 84%. Most errors are verbs and derived nouns of unlisted paradigms. The penultimate syllable alone
would give 38.3% of the dev forms. Vowel reduction follows the stress, so most segment errors are stress errors too.

The accented forms and WikiPron `bul_cyrl_narrow` are Wiktionary data (CC BY-SA), used for scoring only.

## Notation

`a/ɐ ə e i o u`, `ɫ/l`, `ɲ`, `ʲ`; the stressed ending of `чета, четат, града, градът` is `ə`. `tools/collapse_bg.py` merges o/ɔ, e/ɛ, l/ɫ
and keeps vowel reduction and palatalisation.

## Ordinals (2026-12-23)

`18-и`, `5-а`, `4-о` take the bare ending; `Борис III`, `II световна война` are ordinals.

## Stressed suffixes (2026-12-23)

Stressed on the suffix: `-як -яч -яр -лък`, `-отия`, `-джия -чия`, `-илище -алище` (the vowel before л), `-тик -хник` of persons (`техник`). Source: Patseva 2024, monograph
of Sofia University, tables 11 to 18,
https://slav.uni-sofia.bg/wp-content/uploads/2024/12/2024_Patseva_monografia_Morfologichni_i_-prozodichni.pdf. On the 36,947
WikiPron dev words (`tools/eval_rules.py bg`): 66.4% before, 66.5% after, 4.4% phone errors; unstressed `-як` and `-тик` (`лиляк`, `паяк`, `авиатик`) are lost. The accented list was not scored again.

## Known limits

- Homographs (`пара` steam / coin, `вълна` wave / wool) take one reading; an accent typed in the text (`пара́`) is obeyed.
- The numerals 1 and 2 before a unit are masculine, so feminine and neuter units are not in the table.
- The first-person and short-article ending `ə` for stressed `-а` is known for a word list only (`SCHWA_A`).

## Compounds with digits

`30-годишна` is one word, тридесетгодишна. Source: https://bg.wikipedia.org/wiki/Тридесетгодишна_война; the other numbers and adjectives follow it, no rule was found.
