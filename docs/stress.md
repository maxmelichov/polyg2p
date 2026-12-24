# Stress: how often it is on the right syllable

The word scores of the other pages mostly leave stress out. This page counts it, for the output of the program with the data of the Python package (no optional share-alike lexicon), on frequent words
of two syllables or more (word lists of `wordfreq`; for Italian and Albanian of film subtitles). One mark per word is compared: the primary stress, or the secondary mark of a function word (`pˌeɾo`).
A fifth of the words, the test part of the word lists, was left out. "Kept aside" is a third of the rest, scored once and not read for errors.

The references serve this count only, nothing of them is in the program: the spelling rule where the written accent decides (Spanish, Portuguese, Catalan, Galician, Greek), the fixed place (Hungarian, Czech), else the
transcriptions and accented headwords of Wiktionary, for Slovene Sloleks. They have errors and homographs of their own (Bulgarian *живота*, Turkish *sorun*, Lithuanian forms with two readings), so a few wrong words are the reference's.
`n` differs a lot: under about 200 words a figure is a rough one.

| language | reference | n | right | n aside | right |
|---|---|---|---|---|---|
| Italian, before 2026-12-24 | Wiktionary | 2,696 | 93.9 % | 1,299 | 94.5 % |
| Italian, now, development ([details](results/it.md)) | Wiktionary | 2,696 | 99.1 % | 1,299 | 98.2 % |
| Spanish | spelling | 2,657 | 99.4 % | 1,317 | 99.2 % |
| Portuguese, Brazil | spelling | 2,624 | 99.5 % | 1,243 | 99.5 % |
| Portuguese, Portugal | spelling | 2,624 | 99.9 % | 1,243 | 99.8 % |
| Catalan | spelling | 2,537 | 99.9 % | 1,312 | 99.8 % |
| Galician (dictionary words, not by frequency) | spelling | 3,930 | 99.0 % | 1,929 | 98.9 % |
| Greek | spelling | 2,490 | 100.0 % | 1,221 | 100.0 % |
| Hungarian | first syllable | 2,667 | 100.0 % | 1,339 | 100.0 % |
| Czech | first syllable | 2,660 | 100.0 % | 1,332 | 99.9 % |
| Lithuanian | Wiktionary | 1,598 | 98.4 % | 811 | 98.2 % |
| Bulgarian | Wiktionary | 2,057 | 95.1 % | 1,037 | 93.1 % |
| Croatian, Serbian | Wiktionary | 1,030 | 92.2 % | 523 | 92.2 % |
| Slovene | Sloleks | 2,402 | **73.8 %** | 1,199 | **72.6 %** |
| Russian | Wiktionary | 398 | 100.0 % | 170 | 100.0 % |
| Ukrainian | Wiktionary | 250 | 99.6 % | 125 | 100.0 % |
| German | Wiktionary | 488 | 99.4 % | 208 | 98.6 % |
| English | Wiktionary | 246 | 99.6 % | 121 | 100.0 % |
| Dutch | Wiktionary | 252 | **89.3 %** | 128 | 92.2 % |
| Danish | Wiktionary | 210 | 99.5 % | 112 | 100.0 % |
| Romanian | Wiktionary | 211 | 97.6 % | 103 | 99.0 % |
| Albanian | Wiktionary | 208 | 97.6 % | 97 | 91.8 % |
| Swedish | Wiktionary | 135 | 97.8 % | 79 | 97.5 % |
| Turkish | Wiktionary | 92 | 92.4 % | 58 | 93.1 % |
| Norwegian Bokmål | Wiktionary | 82 | 98.8 % | 39 | 100.0 % |

The rows of German to Norwegian, Russian and Ukrainian rest on the about 600 most frequent words, Albanian on 2,500, as far as they have a transcription with a stress mark.
Italian: both rows were computed with the built program. An earlier version of this page gave 99.2 % / 97.5 % from a Python copy of the rule. Both columns of "now" are development figures, since words were
corrected after a look at those kept aside. The clean figure is that of 8,546 new, rarer words, scored once: **94.6 %** (before 91.2 %).
Not counted: Basque (no reference with stress marks), Latvian, Estonian, Finnish and Polish (fixed place, not looked at here), Macedonian (31 words only).

## What is wrong, and what could be done

| language | commonest classes | proposal |
|---|---|---|
| Slovene | words in *-ija -ije -iji -ijo* (*Slovenija* `slɔʋɛnˈija`, *republike*); two syllables with the stress on the last (*tako*, *strani*, *sedaj*, *imel*); *-osti*, *-ajo*, *-ejo* (*vrednosti*, *morajo*) | rules for these endings (stress before *-ija*) and a list of frequent words, from a grammar with free licence; the optional pack settles it (its page) |
| Dutch | first syllable stressed in compounds with *waar- daar- ver- op-* (*waarom*, *daarmee*, *vanaf*, *opnieuw*); learned words (*programma*, *december*, *project*, *controle*, *direct*); weak words without a mark (*gehad*, *waarheid*) | *waar- daar- hier-* + preposition: stress on the preposition; endings *-ect*, *-ember*, *-amma*, *-ole*; a short list |
| Croatian, Serbian | nouns from other languages (*period*, *metoda*, *planeta*, *signala*, *festival*); verbs and participles with a prefix (*donese*, *razume*, *došla*); oblique cases in *-ini -iku -ika* (*visini*, *obliku*) | the case forms take the stress of the nominative; stems of the learned words |
| Bulgarian | nouns with an unexpected place in the definite form (*луната*, *труда*, *реда*); verbs of the second conjugation (*победи*, *загуби*, *сподели*, *покани*); adjectives (*добри*, *червена*) | lexical: an accent dictionary with an open licence |
| Turkish | *değil*, *herkes*, *orada* | a list of the words not stressed on the last syllable |
| Albanian | *stuhi*, *pastroj*, *gjërave*: too few to form a class | nouns in stressed *-i*: a list |
| Lithuanian | adverbs in *-ai* (*bendrai*, *keistai*, *būtinai*); genitive plural in *-ų* (*menų*, *jėgų*) | adverbs: the stress of the adjective |
| Spanish, Portuguese, Galician | accents left out in writing (*razon*, *despues*), English names, Galician texts in the spelling with *-çom* | none needed |
| the others | single words (*artikel*, *liksom* in Swedish; *alene* in Danish) | none |
