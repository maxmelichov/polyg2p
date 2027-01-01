# Russian

Rules of the Moscow norm, stress from dictionaries, and a small context model for the words that a dictionary cannot decide. Latin-script words inside Russian text go to the English engine.
The rules are a port of [Russian-G2P](https://github.com/maxmelichov/Russian-G2P).

The stress dictionaries (`ru_*.lex`) are in the Python package. **Without that data folder** every word of two or more syllables gets its stress from a guess by its ending, which is wrong for about half
of the 3,200 most frequent forms: pass `--data`. The `g2p` command says so on stderr when it finds no `ru_accents.lex`.

## Homographs and ё

The stress of замо́к / за́мок, цепи́, стены́ and е/ё (все / всё, чем / чём) need the sentence. Two models are compiled in. A small one looks first; the large one (`ru-ctx.g2p`, 15 MB) is asked
only where the small one is not sure. They learned from the context models of RUAccent.

| | n | right |
|---|---|---|
| stress of a homograph, the reading chosen by a person, Tatoeba sentences | 191 | 86.4% (RUAccent 92.7%) |
| ё restored in sentences whose writer typed it, Tatoeba and Common Voice | 533 | 97.6% |
| е kept in the same sentences | 31 | 71% |

With RUAccent the large model agrees in 97% of the homographs and 93 to 97% of the е/ё words, on sentences that it was not trained on. *Небо* is often restored as *нёбо*.

- `data/ru_stress_exceptions.tsv` and `data/ru_hom_single.tsv`, compiled in, hold forms that are read one way in every sentence (была́, поняла́; могут, быстро).
- A `ru-ctx.g2p` in the data folder replaces the built-in copy; the small model is then not used.
- `POLYG2P_RU_CTX=0` turns both models off. Homographs then take the dictionary's first candidate; все/всё keeps the dictionary spelling.

## Accuracy

Words of Wiktionary (WikiPron, 322,915 words that were also used while the rules were written), with the stress scored through vowel reduction: 95.5% right, 96.0% weighted by frequency.

## Speed

On one core of a Ryzen 7950X about 4,600 Tatoeba sentences per second, long news sentences 220. A line of more than 120 characters is read sentence by sentence. arm64 processors use an int8 kernel that
changes 5 of 20,000 sentences; see [Platforms](platforms.md#differences-between-processors).

## Prepositions

`на столе`, `под окном`, `в парк`, `с другом`: a preposition directly before a word loses its stress, its vowel reduces
like a pretonic vowel and its last consonant takes the voicing of the next sound (`nə stɐlʲˈe`, `pəd ɐknˈom`, `f park`,
`z drˈuɡəm`). A preposition before a conjunction or a pause (`за и против`) keeps its full form;
`через` and `перед` keep their weak stress and only assimilate. After a hyphen, `-то`, `-либо`, `-таки` and `-ка` are
unstressed (`что-то`, `скажи-ка`), and `кое-` keeps a weak stress. Fixed phrases with a stressed preposition (`на́ уши`, `за́ город`)
are not listed: they vary in modern speech.

## Abbreviations, signs and acronyms

An abbreviated noun takes the case of its sentence: `в г. Москве` в городе Москве, `на ул. Ленина` на улице Ленина,
`см. стр. 5` смотри страницу, `к № 5` к номеру, `у проф. Иванова` у профессора, `к 1990 г.` к … девяностому году. The preposition decides first; of two cases the ending of the name
(`в г. Москву` в город), then a word of going in the same clause (`приехал из г. Сочи в г. Тверь`). Without a preposition an adjective, a noun or a verb before it may show the case. Where nothing decides the noun
stays in the nominative.

On 677 lines of Wikipedia articles that were not read while the rules were written, the writer's own case was found in 88.6%. Still wrong: plurals (`имеются ул. Лебедевского и Ляпидевского`), a verb
of going that follows (`В г. Омск прибыл`), the genitive after a verb, and `№` and `ст.` whose case only the whole sentence shows.

Acronyms are read by the names of their letters when they have no vowel (`СССР`, `РПЦ`) or their only vowel is the first or last letter
(`УТП`, `ФМБА`); others are words (`МИД`, `ООН`), and so are `СМИ`, `СКА`. What is in the dictionary in small letters is a
word in capitals too (`Я ВСЮ ночь`), except for the acronyms on a short list (`МГУ`, `ЭВМ`, `УК` ...); only that list and
the ones without a vowel are spelled in a line of three and more words in capitals or without the data folder. `ГИБДД` is ги-бэ-дэ-дэ, `США` сэ-шэ-а, `ФРГ` фэ-эр-гэ, `ФБР` фэ-бэ-эр.

## Numbers in running text

A number has the case and gender of its sentence: `с 5 до 10` с пяти до десяти, `2 книги` две книги, `в XXI веке`, `5-летний`, `до 50 км/ч` до пятидесяти километров в час,
`до 1,5 млн` до одной целой пяти десятых миллиона, `купил 1000 книг` купил тысячу книг, `видел 21 студента` видел двадцать одного студента. Preposition, noun ending, month, year
and century words decide.

- Centuries and years in a span: `в XIX–XX вв.` в девятнадцатом–двадцатом веках, `с 1941 по 1945 гг.`, `в 1920–1930-х гг.`
- Times: `до 18:30` до восемнадцати тридцати, `к 9:00` к девяти часам, `в 18:30` в восемнадцать часов тридцать минут. Scores, scales and verses (`2:1`, `масштаб 1:100`, `Ин 3:16`) are no times.
- Prices: `около $15` около пятнадцати долларов, `1 250,50 руб.` 1250 рублей 50 копеек.

Tatoeba sentences whose writer spelled the numeral out, given in digits (959 sentences kept apart and scored once): 96.9% are read as written; espeak-ng, by its own reading of the words, 28.5%.
