# Russian

The Russian engine is a port of
[Russian-G2P](https://github.com/maxmelichov/Russian-G2P): Moscow-norm rules,
stress from tiered dictionaries, and a context model for the words a
dictionary cannot decide. Latin-script words inside Russian text go to the
English engine.

## Port fidelity

Without context models, the Rust port gives output identical to the Python
original on:

| test set | size |
|---|---|
| gold words | 845 |
| synthetic words | 555k |
| sentences | 28.8k |

The sentences were compared before the changes below (prepositions, numbers, abbreviations), which the original does not have.
The original also puts a full stop behind a line that has none. The port did so too until December 2026; now a line ends as it was
written, as in every other language (`молоко` `məɫɐkˈo`, `молоко.` `məɫɐkˈo.`).

It is about 25× faster per word. The 3.19M-form stress dictionary is
memory-mapped instead of taking about 1.5 GB of RAM.

## Homographs and ё

Homograph stress (замо́к / за́мок, цепи́, стены́) and е/ё (все / всё, чем / чём)
need the sentence. Russian-G2P uses RUAccent's two ONNX models for this, a
351 MB BERT and a 14 MB tagger. polyg2p replaces both with one
14M-parameter character-level student, `ru-ctx.g2p`, distilled from them.

Training sentences contain a homograph: Tatoeba, plus Leipzig news, web and Wikipedia sentences chosen for the rarer homographs.
Sentences whose writer spelled всё / чём / нём with ё are also trained in a copy where every ё is written е, so the student restores
ё in text that omits it. Teacher labels come from `tools/ru_label_ruaccent.py` (before 2026-11-29 from `tools/ru_distill.py`);
training is `tools/train_ru.py`.

### How well it follows its teacher

Earlier versions of this page gave 96.1% of the homograph decisions, 95.1% of whole sentences, 89.0% without ё and 98.4% of the ё
words on "5,000 held-out Tatoeba sentences", and 90.5% on news and Wikipedia. Those figures are withdrawn:

- the 5,000 sentences chose the checkpoint (`tools/train_ru.py` keeps the one with the best score on them), so they were development
  data, not a test;
- the copies without ё were made before the sentences were divided and all went to training, so the model had seen the ё-less form of
  held-out sentences with всё / чём / нём, with the answer;
- they belong to the student of 2026-10-30; the one that ships was trained again on 2026-11-29.

Both tools now set the 5,000 aside first and leave their copies, and every other row with the same words, out of training. The student
has not been retrained since.

Measured anew on 2026-12-23 with `tools/ru_agreement.py`, once, on sentences that neither trained the student nor chose it. The list of
training sentences is not kept, so the test sentences are of two kinds: Tatoeba sentences added from 2026-11-30 on,
after the student was finished (CC BY 2.0 FR, export of 2026-12-19), and the Russian sentence collection of Common Voice (CC0), which was not among the sources.
Every sentence equal to an older Tatoeba sentence (1.24 million) was taken out, with ё = е and case and punctuation ignored. A chance
overlap of Common Voice with the Leipzig sentences cannot be excluded. е / ё counts the words все чем нем небо берет узнаем узнает осел.
Taken are sentences of 4 to 40 words without digits or Latin letters. Only sentences equal to an older one are removed: a variant of an older
Tatoeba sentence, with another name or tense, may be in the new set, so that row may be a little high.

| test set | sentences with a decision | stress of a homograph | dictionary's first candidate | е / ё | every decision the same |
|---|---|---|---|---|---|
| Tatoeba, added since 2026-11-30 | 930 | **97.0%** (954 of 983) | 43.3% | 92.9% (78 of 84) | 96.2% |
| Common Voice, at random | 2,790 | **96.7%** (2,793 of 2,889) | 46.2% | 96.5% (417 of 432) | 96.1% |

This is agreement with the teacher (RUAccent turbo3.1), not correctness: the teacher errs too. What is right was measured in two ways:

- ё, by the writer: sentences of both sets that spell всё, чём, нём ... with ё, given without any ё: 97.6% of the ё restored (520 of
  533); of the words with е in the same sentences 71% stay е (22 of 31, too few for a firm figure);
- stress, by a person's choice: 86.4% of 191 sentences, the teacher 92.7% ([heteronyms](heteronyms.md#russian-measured-no-change)).

The student expects a sentence-final stop, so a line without one (`уже`, `Она уже ушла`) is given
to it with a final `.`: the bare line then reads its homographs as the stopped one does. The stop is not in the output.

## Stress exceptions

`data/ru_stress_exceptions.tsv` is compiled into the crate and checked before the lexicon tiers. It lists
context-free forms that the dictionary tiers or the context student get wrong, for example the past tense of
*быть* (была́) and the *-ла* past of *понять*, *поднять*, *принять* (поняла́, подняла́, приняла́, приняла́сь), where the
lexicon also lists a first-syllable variant and the student picks it. The rows follow one rule of grammar: in these
verbs the feminine stresses its ending, the other past forms an earlier vowel. Real homographs are not listed.
Because the table is built in, it applies with no data folder too.

`data/ru_hom_single.tsv` holds 2,582 forms of the homograph table that are no homographs in practice (могут, быстро): the student is
not asked about them. Until 2026-12-23 they came from OpenRussian and Wiktionary (CC BY-SA). They are now the forms RUAccent (MIT)
reads with one stress in at least 99 % of ten or more sentences (`tools/ru_single_stress.py`). On 1,692 accented words of the dev
sentences: old table 95.7 %, new 95.9 %, no table 95.4 %; about 6 words in 100,000 of running text change.

Without the data folder every polysyllable gets the suffix guess, so stress is wrong on about half of the 3,200
most frequent forms; pass `--data` (or the Python wheel's bundled data) for
real use. The `g2p` command says so on stderr when it finds no `ru_accents.lex`.

`афера` is in the table too: the ё dictionary writes афёра, which the norm rejects.

## Cost and switches

The student is needed only in sentences that contain a homograph (17% of Tatoeba, 37% of news), but one pass takes 0.2 to 0.3 ms per
letter on one core of a Ryzen 7950X, a hundred times the rest of the work. So a small model looks first, and the student is asked only for
the words that one is not sure of ([The first look](#the-first-look)). On that core Russian reads about 4,600 Tatoeba sentences per second, 530 without
the first look; long news sentences 220, before 70.

- A line of more than 120 characters is read sentence by sentence, one pass for all words of a sentence that are still open.
- An int8 copy of `ru-ctx.g2p` (15 MB) is compiled into the
  crate, so Russian works with no data folder.
- A `ru-ctx.g2p` in the data folder overrides the built-in copy.
  The first look was trained on the built-in copy, so with a file of your own it is not used: a copy of `data/ru-ctx.g2p` there is the
  way to have every question answered by the student.
- `POLYG2P_RU_CTX=0` turns both off. Homographs then take the
  dictionary's first candidate; все/всё keeps the dictionary spelling (no neighbour-word rule).

On aarch64 CPUs with the dot-product extension, Apple Silicon included, the
int8 weights run an inline-assembly `sdot` kernel. It is 3× faster than the
f32 math and changes 5 of 20,000 Tatoeba sentences. `POLYG2P_INT8=0` forces
f32.

Building with `RUSTFLAGS="--cfg polyg2p_portable"` removes both the int8 kernel
and the NEON f32 tiles, so arm64 output matches x86_64 bit for bit (see
[Platforms](platforms.md#differences-between-processors)).

### The first look

`ru-glance.g2p` (1.1 MB, compiled in, `src/ru_glance.rs`) is an encoder of two layers over whole words: ten words on each side of the word in
question, each as itself, its endings and its beginning. It repeats the student (`tools/train_ru_glance.py`; sources in `NOTICE`). From the word, the length of the sentence and the lead of the best
reading over the next it knows the odds of an error, and it answers only where they are small. 107 words that the student reads one way in 99.8 %
of 300 and more sentences (Тома, деньги, потом) always get that reading.

How often its answers are the student's, on sentences in none of the training rows (equal sentences removed, with ё = е and case and
punctuation ignored):

| text | sentences | questions | answered | the student's answer | sentences whose phonemes change |
|---|---|---|---|---|---|
| Tatoeba | 80,650 | 15,644 | 93.1% | **99.68%** (14,522 of 14,568) | 0.06% |
| Wikinews | 60,000 | 28,351 | 80.7% | **99.51%** (22,775 of 22,888) | 0.24% |
| Common Voice (a source not trained on) | 14,926 | 3,941 | 87.7% | 99.59% (3,442 of 3,456) | 0.09% |

The bar for an answer was raised once after a look at such counts, so the rows are close to unseen, not fully.

Of the changed sentences 60 were read (not by a native speaker): the new reading is right in 41, the old in 18, one word has both.

On sentences with a person's choice ([heteronyms](heteronyms.md#russian-measured-no-change)) nothing is lost: stress 170 of 191 (the student
alone 169), ё 592 of 679 (593).

## Data

The stress dictionaries (`ru_*.lex`) are built from RUAccent's dictionaries,
MIT since July 2026:

```console
uv run tools/ru_build_lex.py /path/to/Russian-G2P/ru_lexicon data-out
```

Without them, stress falls back to suffix rules and is often wrong. The
Python wheel bundles them.

## Prepositions are proclitics

`на столе`, `под окном`, `в парк`, `с другом`: a preposition directly before a word loses its stress, its vowel reduces
like a pretonic vowel and its last consonant takes the voicing of the next sound (`nə stɐlʲˈe`, `pəd ɐknˈom`, `f park`,
`z drˈuɡəm`); `то` after a hyphen (`кто-то`) is unstressed. A conjunction or particle after the preposition (`за и против`)
is not a stress host, so the preposition keeps its full form; stranded prepositions (before punctuation) are unchanged.
`через` and `перед` keep their weak stress and only assimilate. After a hyphen, `-то`, `-либо`, `-таки` and `-ка` are
unstressed (`что-то`, `кто-либо`, `всё-таки`, `скажи-ка`), and `кое-` keeps a weak stress like `через` (`кое-что` `kˈojɪ ʂto`). Fixed stressed-preposition phrases (`на́ уши`, `за́ город`)
are not listed: they vary in modern speech.

Consequence for `tools/ru_parity.py`: the sentence-level comparison with the Python original now differs on exactly these
words (checked on the first 12 mismatches and 2,500 sentences: every difference is a preposition or `-то`); the
word-level parity is unchanged (845/845 gold words, 555,229/555,229 Wiktionary words exact).

## Abbreviations, signs and acronyms (2026-12-23)

An abbreviated noun takes the case of its sentence (`src/ru_case.rs`): `в г. Москве` в городе Москве, `на ул. Ленина` на улице Ленина,
`см. стр. 5` смотри страницу, `к № 5` к номеру, `у проф. Иванова` у профессора, `к 1990 г.` к … девяностому году.

The preposition decides first. The table is a simplification of Русская грамматика 1980, §§ 1657–1658
([rusgram.narod.ru](http://rusgram.narod.ru/1645-1668.html)), where по and с take three cases and в, за, между, на, о and под two:

- в and на (accusative or prepositional), за and под (accusative or instrumental) and с (genitive or instrumental) keep two;
- left out are the prepositional and most of the accusative after по (only `с № 5 по № 10` has it), the accusative after с and о, and the
  genitive after между;
- с takes the instrumental after соответствии, сравнению, связи, вместе, рядом, наряду and the like (`в соответствии со ст. 68` со статьёй).

Of two cases the ending of the name decides, since a town name agrees with город ([gramota.ru, «Как склонять географические
названия»](https://gramota.ru/biblioteka/spravochniki/pismovnik/kak-sklonyat-geograficheskie-nazvaniya)): `в г. Москву` в город. If it says
nothing, a word of going in the same clause asks for the accusative (`приехал из г. Сочи в г. Тверь`, `уехал работать в г. Омск`,
`переименована в ул. Мира`): идти, ехать, лететь, бежать, плыть, везти, вести, нести with their prefixes, in the past and in every person, and
words like вступить, доставить, вылет. It does not when

- another verb stands nearer (`приехал и живёт`, `приехал и купил дом`), or the place is named already (`поступил в школу в г. Омск`);
- the subject goes on or comes out and does not go anywhere (`занятия идут`, `бои шли`, `газета выходила`), and so with прошёл, пройдёт.

Otherwise the noun says where something is (`были в г. Саратов` в городе, `за ул. Ленина` за улицей). After и and или the second noun takes the
case of the first (`с акад. Сахаровым и проф. Петровой`).

Without a preposition an adjective shows the case (`самый большой г. Европы`), a noun asks for the genitive (`мэр г. Омск`), and a verb that
cannot have the noun as its subject for the accusative (`откройте стр. 15`, `перекрыла ул. Тверскую`). Where nothing decides the noun
stays in the nominative.

Test (`tools/ru_case_test.py`): lines whose writer spelled such a noun out. Taken are lines that hold one of eleven nouns (город, улица, площадь,
область, страница, профессор, дом, квартира, номер, статья, глава) exactly once, in a singular form, before a name in a capital or a number; область
stands after its adjective. The noun is put into its abbreviation, and right is a reading in the same words as that of the written line.

- First set: 917 lines, 535 of Russian Wikipedia, 362 of Tatoeba and 20 of Common Voice, at most 400 of one abbreviation. The rules were made on it.
- Second set: 677 lines of 48 other Wikipedia articles, at most 200 of one abbreviation, drawn on 2026-12-24. No line of it was read, but it was scored with several versions of the rules, so it is no longer an unseen set.

| set | before | version of 2026-12-23 | now |
|---|---|---|---|
| first, part used for the rules | 75 of 604 (12.4%) | 512 of 604 (84.8%) | 542 of 604 (89.7%) |
| first, every third line | 35 of 313 (11.2%) | 250 of 313 (79.9%) | 272 of 313 (86.9%) |
| second | 81 of 677 (12.0%) | 583 of 677 (86.1%) | **600 of 677 (88.6%)** |

The thirds are cut by the sha256 of the written line. Before 2026-12-24 they were cut by the program's own output, so lines changed sides
from one version to the next, and some of the third that was called unseen had been read as errors: it is no untouched test. Of the second set
only the totals were looked at, more than once.

The choice between where and where to, after в and на, was measured alone, each time with the rules finished before, on places where the writer
shows it. The first two rows have город, улица or площадь written out before a name; the third has a town name of the masculine
(`в Томск`, `в Томске`), which was put as `в г. Томск`:

| places | n | prepositional everywhere | rules before | now |
|---|---|---|---|---|
| 50 Wikipedia articles, since then read for the rules | 115 | 98 | 109 | 115 |
| further articles, not read before | 65 | 53 | 64 | 64 (98%) |
| the same further articles, town names | 350 | 222 | 315 | **329 (94.0%)** |

Of the 21 errors in the last row 16 are accusatives without a word of going before them (`в Хабаровск прибыл`, `вызова в Хабаровск`), 5 are places
after one (`переведена на немецкий язык и издана в Берлине`).

Still wrong: plurals (`имеются ул. Лебедевского и Ляпидевского`), a verb of going that follows (`В г. Омск прибыл`), the genitive after a verb, and `№` and `ст.` whose case only the whole sentence shows.

In a span of centuries or years each number is read in the case of the preposition: `в XIX–XX вв.` в девятнадцатом–двадцатом веках, `к XVI–XVII вв.`
к шестнадцатому–семнадцатому векам, `с XV по XVII вв.` с пятнадцатого по семнадцатый век, `с 1941 по 1945 гг.` по … сорок пятый годы, `в 1920–1930-х гг.`
в … двадцатых–… тридцатых годах.

A time takes the case of its preposition too: `до 18:30` до восемнадцати тридцати, `к 9:00` к девяти часам, `с 9:00 до 18:00` с девяти до
восемнадцати часов, `в 18:30` в восемнадцать часов тридцать минут. Scores, scales and verses (`2:1`, `масштаб 1:100`, `Ин 3:16`) are no times.

Prices have the number first (`около $15` около пятнадцати долларов, `1 250,50 руб.` 1250 рублей 50 копеек), and `с 21 рублём` is
instrumental, `с 21 рубля` genitive.

Acronyms are read by the names of their letters when they have no vowel (`СССР`, `РПЦ`) or their only vowel is the first or last letter
(`УТП`, `ФМБА`); others are words (`МИД`, `ООН`), and so are `СМИ`, `СКА` ([gramota.ru, «Как правильно употреблять
аббревиатуры»](https://gramota.ru/biblioteka/spravochniki/pismovnik/kak-pravilno-upotreblyat-abbreviatury)). What is in the dictionary in small letters is a
word in capitals too (`Я ВСЮ ночь`, `ЖДУ ТЕБЯ`), except for the acronyms on a short list (`МГУ`, `ЛГУ`, `ЭВМ`, `НЛО`, `УК` ...); only that list and
the ones without a vowel are spelled in a line of three and more words in capitals or without the data folder. `ГИБДД` is ги-бэ-дэ-дэ (the same page). `США` сэ-шэ-а, `ФРГ` фэ-эр-гэ and `ФБР` фэ-бэ-эр have
the spoken names, and `Л` is эл. Words in -ОУ of four and five letters are school types (`МБОУ`, `ФГБОУ`: letters), those in -СК towns (`ОМСК`).

## Numbers in running text (2026-12-22)

A decimal fraction after a preposition inflects in every part: `до 1,5 млн` до одной целой пяти десятых миллиона, `на 2,1%` на две целых одну
десятую процента.

`src/slavic_num.rs` gives a number the case and gender of its sentence: `с 5 до 10` с пяти до десяти, `2 книги` две книги, `в XXI веке`, `5-летний`, `до 50 км/ч` до пятидесяти километров в час, `1,5 млн` миллиона. Preposition, noun ending, month, year
and century words decide; units, thousands and millions are written out before the number is read.

A thousand is accusative (`купил тысячу книг`, `через тысячу лет`, `заплатил двадцать одну тысячу рублей`) after a preposition with that case, a verb
of measure (стоит, составляет, длится, должен) or a verb form that stands before an accusative in Tatoeba (`data/counted_case.tsv`). The subject (`пришло
1000 человек`) and whatever the sentence leaves open keep the nominative. 1 and 21 before a genitive in -а are одного (`видел двадцать одного студента`).
Check: sentences in which a writer spelled тысяча out, given with `1000`: 180 of 203 Tatoeba sentences get the writer's form, 33 before; of the 39 that
the word list was not learned from 35, before 6 (the sentences still wrong were read while the rules were written). Common Voice, not read: 5 of 6, before 2.

Benchmark: Tatoeba sentences with spelled-out numerals, the numerals rewritten as digits; right = the digits are read exactly as
the writer spelled them (for espeak-ng: as espeak-ng reads the spelled-out sentence). Cut by sha256 of the sentence before
scoring; test was scored once.

| set | part | n | before | after | espeak-ng |
|---|---|---|---|---|---|
| spelled-out numerals | dev | 3 824 | 73.1 % | **97.4 %** | 25.8 % |
| spelled-out numerals | test | 959 | 72.6 % | **96.9 %** | 28.5 % |

## 2026-12-25: frequent words

- ё: `полет подъем объем козел наем` always, `звезды сестры` in a sentence of one or two words, `все` before a closing predicate in -о (Все понятно).

## 2027-01-01: words, short forms and loans

- *t* and *d* that are not said (*голландцев*, *рентген*), voiced *ц* and *х*, stress of participles and of *трёхлетний*, 40 checked words.
- Short forms in small letters are said by letters (*сша*, *мвд*); *намного* has g; *левой*, *смеси*, *малую* are the common words, not rare forms in ё or with another stress.
- Words whose stressed е is always ё are read so in every sentence (*колеса*, *щеки*, *Федор*, *шофер*); *четыре колеса* keeps its other stress. *Начался*, *вещей*, *должностей*, *черта*; *помощник* with шн; hard consonants in *индекс*, *бренд*, *эссе*, *коктейль*.

WikiPron, development words (322,915; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 94.6% | 95.9% |
| now | 95.5% | 96.0% |
