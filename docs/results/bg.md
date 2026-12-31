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

## Stress by ending, silent т, stressed -а (2026-12-23, corrected 2026-12-24)

| WikiPron, dev | words | before | after (2026-12-23) |
|---|---|---|---|
| two thirds | 24,709 | 84.1% | 88.4% |
| the other third | 12,238 | 84.2% | 88.5% |

Both parts are development figures: the counts of the other third, and some of its words, were seen while rules were chosen.
The corrections of 2026-12-24 are not in the table. Counted by stems held apart, with a copy of the stress lookup: the stress fits the list for 20,740 of 24,230 words before, 21,740 on 2026-12-23,
21,855 now, and in the other third for 10,302, 10,708 and 10,742 of 11,973.

- Stress by ending and suffix: `data/bg_stress.txt`, "Endings of 2026-12-23". Source: Patseva 2024 (address above): the imperative -ѝ -ѐте p. 82, -ател -ител p. 147, -анин p. 167, `чета` `мета` `плета` `сека` `пека`
  `бода` with an unstressed root p. 174, `кова` `кълва` `рева` and `бера` `брах` `бранѐ` pp. 174 and 175, the third conjugation keeps its stress and -ние is stressed on the vowel before it p. 176 (plural `намерѐния`, `приложѐния`, `отношѐнията`),
  second parts such as -лог are often stressed p. 223.
- Without a source: the other verb roots of the same class (`веда`, `дам`, `неса`, `умра` ...), -ава, -ун, -ут, -ап, -стан, loans in two consonants (`продукт`, `транспорт`), the numerals (`единадесет`, `десетте`).
  They are regularities of the word list or own knowledge, and so are the exceptions written beside them (`отидем`, `помним`, `Оксфорд`, `Портланд`).
- т is not said in a group of three after с ш, nor д in здн: `честно` ʧˈesno, `щастлив`, `вестник`. bg.wikipedia.org "Елизия" has the rule with these words, but gives no references, and does not name
  стк, щн, здн (`артистка`, `помощник`, `звездна`): those are by analogy. The list leaves the stop out in all of its 145 words with стн, стл, стк, щн, здн; careful speech may keep it in стк.
- Stressed -а is `ə` in the first person of more verbs (`влека`), and stressed -ат only in verbs (`донесат`, `растат`; not `домат`, `адресат`, `виноват`).
- A lone accented letter (`а́`) stopped the program; fixed.

Read on 2026-12-24: the words whose stress differs from the build before these lines, 184 of the 34,000 most frequent ones and 265 of 30,600 more. Wrong among them were `наме́рения`, `пре́делите`,
`кра́лете`, first persons (`запе́ка`, `произне́са`) and pasts of verbs stressed on the ending (`го́рели`, `ре́вем`, `чести́теше`); they are repaired, after 52 base words were looked up in rechnik.chitanka.info; so are `Разло̀г` (bg.wikipedia.org) and `опако̀ват` (`опако̀вам` there). The plural of -ение
now follows the rule in more groups (-жения -шения -ления -чения -ждения ...): 126 of the 34,000 words change, all to the better by reading, while on the list 17 more words are wrong than right,
participles and nouns in -ене with the same letters (`запа́ления`, `мо́ления`).

Left: the stress of nouns and of verbs of the second conjugation (`диван`, `загубил`) is lexical and needs an accent dictionary with an open licence. The list gives `на`, `съм`, `във` their citation form,
which running text does not have, and writes unstressed first а now `a`, now `ɐ`.

## 2026-12-23: faults of the text pass

1 and 2 agree with the noun (две книги, два стола) by `data/num_gender.tsv`. Units, money and signs take the gender of the table they come from (един километър, едно евро, две евро).

## Voicing between words (2026-12-25)

`от без под над пред зад из след през` take the voice of the next word (`от брат` od brˈat, `под масата` pod mˈasɐtɐ); before, they always ended voiceless.

## 2026-12-25: frequent words

- About 390 frequent words were added to `data/bg_stress.txt` by hand; wrong stress in running text 2.1% to 1.1%.

## 2026-12-26: frequent words

- The 14,500 most frequent words were read with their stress, and about 750 entries were added to `data/bg_stress.txt` by hand: single words, stems, and the families -итет, -етика -истика -матика,
  -слав, -скоп, and the adverbs in -ейки (`правейки`, `знаейки`). Before, every word in -итет but a few had the stress on и.
- `спя`, `спят`, `бдя`, `ща` and the short article of `брега`, `врага`, `страха` end in `ə` as `вървят` does; `госпожа`, `можа` and `занаят` do not.
- WikiPron, development words (their misses were read for the last entries): 89.0% to 90.5%, phone errors 1.6% to 1.4%; the 8,459 frequent ones, weighted by
  frequency, 83.0% to 83.4%, phone errors 4.9% to 4.7% (1.8% to 0.8% with each word counted once).
  Most of what is left by weight is the citation form of `на`, `в`, `към`, `съм`, which a sentence does not have.

## 2027-01-01: words, short forms and loans

- Stress of about 700 more words, verb classes and 90 frequent words.

WikiPron, development words (36,947; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 90.5% | 77.0% |
| now | 91.3% | 77.1% |
