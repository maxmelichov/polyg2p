# Italian (`it`): stress and e/o quality against an independent lexicon (2026-11-28)

> **Note, 2027-01-01.** The scores on this page from before this date were made with
> tables of stress and of open and closed e, o (`data/it_suffix.tsv`, `data/it_open.tsv`) counted on all words, the test words included, so
> they can be too high and none of them is a held-out score. The program still ships
> with tables that know every word; scores on test words now come from a build without them (`tools/held_out_build.py`); see
> [data-files.md](../data-files.md#what-ships-and-what-is-scored).

PhonItalia 1.10 (non-commercial, evaluation only, nothing from it is in the repo) scores 5,000 sampled forms (dev and test
halves cut by md5 parity, test scored once). Italian stress is counted with the glide of -zione/-ia/-io read as notation
(an unstressed i or u directly before the stress mark is the glide j or w), so `tsiˈone` and `tsːjˈone` have the same nucleus count.

Changes:
- Polysyllabic articles and articulated prepositions (della, alla, una, sulla ...) carry the ordinary primary mark, as
  Wiktionary writes them (/ˈdal.la/, /ˈu.na/); only the monosyllabic clitics in `UNSTRESSED` stay bare. They had `ˌ`.
- `tools/it_kaikki.py` builds `it.lex` from the stress-marked IPA of single-word headwords in the kaikki.org extract of
  en.wiktionary, merged over the WikiPron entries (the first transcription listed decides; the alternatives `last`,
  `closed` and `unanimous` scored lower on dev). It settles stress, open/closed e and o and the voicing of z for 85k words.

| test half (n = 2,496 words, 2,411 with stress) | before | after | paired 95 % CI of the gain |
|---|---|---|---|
| stress position, with `it.lex` | 94.2 % | **96.5 %** | +1.5 .. +3.2 |
| word accuracy, with `it.lex` | 95.2 % | 95.9 % | +0.1 .. +1.2 |
| stress position, rules only | 90.8 % | 91.1 % | +0.2 .. +0.6 |
| word accuracy, rules only | 91.8 % | 91.8 % | 0.0 |

What stays wrong is mostly the lexicon's own disagreement with Wiktionary: Wiktionary writes an open vowel for potrebbe,
sarebbe, centri, remi, tutela and lists both qualities for esempio, membro, debba; the lexicon has the closed one. Forms
Wiktionary has no transcription for (conditionals in -ebbe, many derived forms) fall back to the rules.

## Doubled i / u: the glide is the letter before the vowel (2026-12-21)

famiglia has two i and one /i/. `tools/it_stress.py align` had no preference between them and gave the /i/ to the second one, so
`it.lex` stressed famiglia, figlio, servizio, notizia, inizio, alluminio and dunque on the glide (fiʎˈio, servitsˈio, dʊnkˈwe).
A letter without a nucleus is now preferably an i / u directly before a vowel, and an offglide is read as the letter it is written
with (sbraitio /zbrajˈti.o/, aploidia). The PhonItalia score above could not see the error: counting only the nuclei after the
stress, `fiʎˈio` and `fˈiʎo` are equal. Compared on both sides of the stress, over the 81,130 lower-case headwords with a
stress-marked transcription, 657 outputs change: 648 from wrong to right by the automatic comparison; the other nine
(oleificio, tomaificio, reinizio, autoimmondizie, portaimmondizie, raumilio, raumilia, raumiliano, chiunque) were read by hand and
are right too, the comparison counts their other vowels differently. `it.lex` has to be rebuilt with `tools/it_kaikki.py`.

Word table: nessun (was nˈessʊn), ricerche, rimane and rimani (were split as rima + ne, rima + ni), occupo / occupi / occupa / occupano.

## Homographs of the imperative + clitic (2026-12-21)

en.wiktionary lists trovati first as the imperative "find yourself" (ˈtrɔvati) and then as the participle (troˈvati). The builder took
the first entry. An entry glossed as a second-person singular imperative, alone or with a clitic, now decides only when the word has
no other reading (trovati, lasciati, preparati, abituati, stivali, servili). Word table: averla (the verb, not the bird), messe,
ponga, pongo, gregge, greggi, amatori, avevate, desidero.

## Verb endings, elided articles (2026-12-23)

The third person plural in *-sero* (rimˈasero, distrˈussero) and of *-izzare* (organˈizzano), and *estero -a -i -e*, are stressed on the
third syllable from the end (Wikipedia "Italian conjugation": *dissero*, *che amassero* aˈmassero; en.wiktionary *èstero*). `l'80%`,
`dell'11` and `dell'FBI` keep the elided article and join it to the number or the first letter name (`lotːˈanta`, `dellˌɛffebˌiˈi`); in capitals
only before a consonant, *UE* and *IA* (`L'FBI`, `L'UE`), since `L'ALTRO`, `D'UN` are words.

## 2026-12-23

- Ordinals above ten: `il 50º` cinquantesimo, `il 1.000º` millesimo (Unicode CLDR, number spelling); without an article, a counted noun or a name (`un angolo di 90º`) the sign is that of degrees. `l'1,5%`, `l'8,25%`: the article joins the whole number, the decimals follow.
* OMS, ONG are spelled; INPS, CISL, ASL, FIAT, INAIL are words, CGIL `ʧˌiʤˌiˈɛlle`. Source: Olivetti, dizionario-italiano.it (entries OMS, ONG, INPS ...).

## 2026-12-23: faults of the text pass

`3,50 €` is tre euro cinquanta.

## Stress without `it.lex` (2026-12-24)

What the Python package does by default. Italian spelling writes the accent only on a final stressed vowel. For every other word the stress rests,
in this order, on: a written accent; a table of frequent words; lists of stems and small classes written by hand (`diavol-`, `cortil-`,
*fantasia*, *formicolio*, *maniaco*); verb forms with a pronoun (*chiederti*, *andarsene*, *dammelo*); endings (*-abile*, *-issimo*, *-iscono*, *-aneo*, *-ellino*);
the third person plural, which keeps the stress of its singular (*inaugura*, *inaugurano*; *partecipa*, *partecipano*). It is known by its ending where names do not share it (*-ettano*, *-eggiano*), else
by a list of about 1,100 verbs: *-rano*, *-gnano*, *-gliano*, *-itano* are also names and adjectives (*Triggiano*, *Camerano*, *toscano*). Then: a last but one syllable that ends in a consonant is stressed
(*attacca*); counts of endings (`data/it_suffix.tsv`); else the last but one syllable. With `it.lex` its entry comes first, and the same rules read the words it lacks.

*au* and *eu* before a consonant are falling diphthongs: *causa* `kˈaʊza`, *Laura*, *pausa*, *restaurano*, *applaudono*, *nausea*. The u is stressed in
*paura*, *baule*, *balaustra*, *bautta*, *cadauno*, *centoundici*, *auguri* and before *-cci* (*reuccio*). Before, the u was stressed in all words with *au* outside the table.
*ai*, *ei*, *oi* before a consonant keep the i as the stressed vowel (*cocaina*, *proibito*, *egoista*), except in *zaino*, *daino*, *traino* and before *-co* (*laico*).

The classes and the diphthong rule are those of R. Fornaciari, *Grammatica italiana dell'uso moderno* (1882; part 1, chapters 2 and 8), which prints the accent of all its examples, and
of C. Trabalza, *Dal dialetto alla lingua* (1917). Part of the listed stems were also found there or in the dictionaries of P. Fanfani (1879) and
H. Edgren (1901) with the same accent; the others, and the list of verbs, are common words written from knowledge of the language.

*Saul* is *Sàul* (Treccani); *Raul* is used with both stresses and read *Ràul*.

Stress on the right vowel, words of two syllables or more, against the stress marks of English Wiktionary (reference only, nothing of it is in the rules); output of the built program
without `it.lex`. "Before" is the program before 2026-12-24. A fifth of the words, the test part of the word lists, was left out.

| words | n | before | after |
|---|---|---|---|
| **new words, never read, scored once with the final program** (rarer than all lists below) | 8,546 | 91.2 % | **94.6 %** |
| of these stressed on the third syllable from the end | 1,174 | 62.8 % | **78.2 %** |

All figures below are development figures: errors of these words were read, or the words were scored more than once.

| development | n | before | after |
|---|---|---|---|
| 5,000 most frequent (subtitles) | 2,696 | 93.9 % | 99.1 % |
| 5,000 most frequent, first kept aside | 1,299 | 94.5 % | 98.2 % |
| the next 15,000 | 8,243 | 90.2 % | 98.5 % |
| the next 15,000, first kept aside | 4,071 | 91.1 % | 96.8 % |
| words outside these lists, first kept aside | 5,805 | 91.4 % | 96.0 % |
| each word taken out of `it.lex` in turn (computed with a Python copy of the rule, not with the program) | 10,939 | 93.4 % | 98.4 % |

By class, the 1,500 most frequent words each (`wordfreq`), those with a reference (development):

| class | n | before | after | moved, with / without reference | moved to a reading the reference does not have |
|---|---|---|---|---|---|
| *-ina -ino -ine -ini* | 603 | 82.4 % | 97.2 % | 103 / 67 | *sanguina*, *creino*, *velino*, *pelino*, *flamini*, *rivelino*, *notino* |
| *-ola -olo -ole -oli* | 559 | 71.4 % | 97.9 % | 150 / 238 | *consoli* |
| *-ano -ana -ane -ani* | 491 | 62.9 % | 97.8 % | 179 / 222 | *fermano*, *pubblicano*, *spiano* |
| verb in *-er* with a pronoun, *-ersi*, *-erne* | 191 | 72.8 % | 100.0 % | 52 / 889 | none |
| *-ico -ica -ici -iche* | 963 | 95.0 % | 99.8 % | 46 / 35 | none |
| *au eu ou* before a consonant | 362 | 77.9 % | 98.1 % | 83 / 501 | *cauti*, *cauta*, *caute*, *laudano*, *ausa* |

The words of the last column have two readings (*rivelìno* the noun, *rivèlino* the verb), or the mark of the reference is doubtful (*cauti*). The words without a reference were read by eye.
A class is a rule only where nearly all its unlisted words follow it; *-ola* after *z*, *s* or a vowel (*gorgonzola*, *piazzola*) and the other endings of *-ano* are left to the lists and the counts.

Open and closed e and o, where the stress is right, against the same reference:

| | n | before | after |
|---|---|---|---|
| new words, stress as before | 2,684 | 86.0 % | 86.9 % |
| new words, stress corrected | 76 | - | 84.2 % |

Running text (2,000 sentences, 26,589 words; half from the UD Italian PUD treebank, half from Tatoeba; used to correct the rules): without `it.lex` 540 words (385 different ones) are read
differently. 146 of the 385 could be compared with the reference: 145 better, none worse, one the same. Of the others, read by eye, *yazidi* is worse and some foreign names are neither.
With `it.lex` 99 words changed.

*capitano* is always the noun `kapitˈano`. It is the noun in 180 of the 233 Tatoeba sentences with the word; the verb `kˈapitano` (*mi capitano cose strane*) needs the optional context model.

Still wrong or open: a word with two readings gets one (*fermati*, *svegliati* as the imperative; *desidero*; *benefici* as the adjective); words stressed on the third syllable from the end
that are in no list and no class; verb forms in *-ino* (*cooperino*, *domandino*); rarer verbs in *-ano*; *ou* in foreign words (*Louvre*, *coupon*) is read `ɔʊ`; foreign names.

## 2026-12-25: frequent words

- `ho subito` is the participle subìto unless a participle follows (`ha subito detto` has the adverb); `subita subite subiti` are participles. `ancora` has n before k as the other words.

## 2027-01-01: words, short forms and loans

- Open and closed *e*, *o* by the ending and what stands before it, open vowels of first parts, voiced and voiceless *zz*, hard *gli*, stress in *-eneo*, *-seguono*.
- Word lists once compared with the Festival IFD lexicon, STRESYL and the DiPI; what backs them now is told [below](#2027-01-01-the-word-lists-against-petrocchi).
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).

WikiPron, development words (65,757; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 91.6% | 97.5% |
| now | 95.1% | 98.2% |

## 2027-01-01: stress and vowels after the recount

The ending tables were counted again, first without the test words. That cost frequent words their stress (*saputo*, *puliti*, *recupero*, *scaffale*); mended by:

- counts from Petrocchi's dictionary (public domain) for the stress, and a list of words whose printed accent the rules miss (`data/it_petrocchi.tsv`);
- classes: participles in *-uto -ito -ato*, foreign *-en -ey -ard*, the third person plural with the vowel of the singular.

Against the last release, 30,000 most frequent words without the test words, 1,781 readings changed: 1,048 better, 22 worse, 41 and 39 where both or neither agree with a reference
(IFD lexicon and WikiPron), 631 in no reference. Of the 22, 12 are English words or names now read in English or Italian fashion; the others follow Petrocchi (*voto* `vˈoto`, *colonna*
`kolˈonna`) or have two readings (*partecipate*, *nepal*, *adito*).

## 2027-01-01: open and closed vowels by class

- Closed: the participles of *-durre* and nouns in *-dotto* (*prodotte*, *ridotta*), *tenne* with its prefixes and *antenne*, the *e* of the plural imperative before a pronoun.
- Open: ordinals in all forms (*ventesima*, *centesimi*).
- An imperative keeps its stress before two pronouns or *-tela*: *mettetela* `metːˈetela` as *mettetelo*, *lasciatela*, *apritela*, *mettitela* `mˈetːitela`.
- *fosse*, *fossi*, *volto* have two readings; the more frequent one (the verb, the face) is taken. 56 single words are listed on development words alone, in the marked block;
  *pianeti*, *dintorni*, *quell* follow *pianeta*, *dintorno*, *quello*. The IFD lexicon agrees, as a check only. Two language models were asked about doubtful words too; neither they nor the IFD lexicon
  are a source, and words that only they backed (*Trento*, *icone*) are left as the rules read them.
- *volano* is stressed on the first vowel (they fly): 59 of 76 uses in Tatoeba.

The stressed e/o of 24,687 development words: 95.9% -> 96.2% right (words that were looked at, and the ending tables are counted from them).

## 2027-01-01: the word lists against Petrocchi

The 940 entries that had only been compared with IFD, STRESYL or the DiPI were looked up in P. Petrocchi's dictionaries (*Novo dizionario universale*, 1887-1891, and *scolastico*, 1892; public domain), on the page
images of the University of Toronto copies at the Internet Archive. He prints a grave accent on an open stressed *e*, *o*, an acute or none on a closed one, an accent where the stress is not on the last but one
vowel, and a letter of its own for voiced *z*. [it-petrocchi.tsv](it-petrocchi.tsv) has every entry with its group and the numbers of the images.

| group | entries |
|---|---|
| printed so | 658, and 6 new ones (*scopo*, *scopi*, *spera*, *sonno*, *devono*, *zazzera*) |
| a form of such a word, or under a rule | 37 |
| development words only (marked block) | 90 |
| no source: our own reading, most of them foreign names and loans (block of its own) | 127 |
| Petrocchi prints another reading, ours stays | 28 (20 in the marked block, 8 in the block without a source) |

- How sure the reading is: on 100 shuffled crops of words with a known vowel, every accent was read right. The entries themselves were read sorted by our own vowel, not blind; 100 of them drawn at random and read again
  blind, mixed with 60 other words, agree in all 100.
- *scopo*, *scopi*, *spera*, *sperano*, *speri* are open again and *sonno*, *sonni* closed, as he prints them.
- The 200 most used words whose *e*, *o* had changed on the same day and that he has: 186 as he prints them, 2 not readable, 12 looked at again. *devono* and *Michela* are open now, *gliela*, *gliene* closed like *glielo*.
- Plurals in *-ette* have the vowel of their *-etta*: *barzellette*, *gallette*, *cavallette*, *fossette* closed, *infette* open. French words and the numbers keep the open one (he prints *toilètte*, *tresètte*, *diciasètte*); twelve French names and loans (*Gillette*, *galette*, *paillette*) have no source beyond the French vowel. *palette* and *musette* stay closed: he has them as plurals of *paletta*, *musetta*.
- A verb before *glielo*, *gliene* keeps the stress and the vowel it has alone, also three syllables from the end: *telefonaglielo* `telˈɛfonaʎelo` (not one of his), *rieccoglielo* `riˈɛkːoʎelo`, *proporglielo* `propˈorʎelo` (*perdonagliela* `perdˈonaʎela`; he prints *Perdónagliela*, *Ripòrtagliele*, *pàrlagliene*), and *zazzere* is stressed like his *zàzzere*. *osano* has the stress of *osa*, open as in his *òso*.
- The imperative of a verb in *-gliere*, *-gliare* keeps its stress and vowel before a pronoun too: *toglilo*, *toglielo* `tˈɔʎ-`, *sceglilo* `ʃˈeʎilo`, *svegliami* `zvˈeʎamɪ`, *pigliane* `pˈiʎane` (he prints *Tògli*, *Cògli*, *Accògli*, *Scégliere*, *Svéglio*, *Invòglio*). *tagliatela* stays the plural imperative, *fogliami* and *castigliane* stay as they were, and forms in *-gliati* are not touched. On Tatoeba this changes about 80 uses.
