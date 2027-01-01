# Words with two readings

Some words are spelled one way and read two ways: English *read*, *lead*, *record*, Italian *ancora*, Russian *замок*. In the larger languages the sentence decides.

## English

`en_homograph.g2p`, in the wheel, chooses between the readings of 337 words by the whole sentence (the words and readings are in `data/en_homograph.tsv`). Without the file, or with
`POLYG2P_EN_HOMOGRAPH=off`, they keep the reading of the dictionary.

## Russian

Stress (замо́к / за́мок) and е/ё (все / всё) are decided by a model that is compiled in: [Russian](russian.md#homographs-and-ё).

## The other European languages

`data/hetero_<lang>.tsv` lists the words and their readings, and rules decide between them. In Portuguese and Italian an optional model, `pt-ctx.g2p` and `it-ctx.g2p` in the data directory, reads the
sentence instead. The models are not in the wheel, because their training labels come from share-alike data. `POLYG2P_CTX=0` turns them off; without a model nothing changes.

Share of listed words read right, rules against model, on sentences annotated by hand (Universal Dependencies):

| language | words the model decides | n | rules | with the model |
|---|---|---|---|---|
| Portuguese (Brazil) | 8 | 260 | 83.9 % | 92.7 % |
| Italian | 6 | 116 | 74.1 % | 87.9 % |

French, Dutch, German, Ukrainian and Romanian have a table and rules only. On the same kind of sentences the rules read 97.5 % of the French words (196) and 97.0 % of the Dutch ones (1,667, nearly all *een*) right;
for German, Ukrainian and Romanian there is too little to measure. Spanish, Polish, Czech and Hungarian have no such words that matter.

## Finnish: doubling between words

Finnish doubles the first consonant of the next word after some verb forms (*tule tänne*, *en otak kahvia*). Some of these forms are spelled like others: *antaa* is an infinitive (doubles) or
"he gives" (does not). What the word itself settles is done by rule. For the other words the optional model `fi-ctx.g2p` decides; without it they do not double. On 395 word boundaries labelled by hand
a keyword rule was right in 86.3 %, the model in 93.2 %. It is weakest on "he gives" forms spelled like the infinitive and on nouns spelled like an imperative (*tee*, tea). The possessive
suffix *-nsa* is not covered.

## Cost

A model runs only on sentences with a listed word, one pass per window of 320 characters and at most 32 passes per call; words beyond that keep the rules.
