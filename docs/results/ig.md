# Igbo (`ig`)

Rule file `data/rules/ig.rules`: standard Igbo, Ọnwụ orthography. `ị ọ ụ` are `ɪ ɔ ʊ`, `gb kp gw kw nw ny ṅ gh` are
`ɡ͡b k͡p ɡʷ kʷ ŋʷ ɲ ŋ ɣ`, a nasal before a consonant is syllabic. Ordinary text has no tone marks. 43 frequent words have
their tone from a list (`ụlọ` ʊ˥lɔ˩, `na`, `oge`, `anyị`, the numbers but 6), an eighth of the words of running text; for all others nothing is guessed. Written marks
are read as `˥ ˧ ˩`. Text typed without the dots below keeps `i o u`.

Numbers: 0 to 100 and the powers of ten from UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy) and Chan's
"Numeral Systems of the World's Languages" (Numeralbank copy), "Igbo" (nari, puku, nde, ijeri); otu puku 1000, puku abụọ 2000, narị atọ 300
as in the FLORES-200 sentences.

## Accuracy

Gold: the English Wiktionary's Igbo entries with IPA (100 pages, CC BY-SA, evaluation only), split by `sha256(word) % 5`.
The gold marks tone, the headwords do not, so the broad score counts every tone as an error; `lang` leaves tone out.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 63 words (before the tone list) | 9.5% / 90.5% | 44.9% / 6.9% |
| test, 14 words, scored once 2026-12-22 | 0.0% / 85.7% | 44.4% / 6.0% |

The sets are small, hence `status = indicative`. espeak-ng has no Igbo voice.

`eval_rules.py ig` without `--gold` takes the longer list `wikt_ig`, which also has single letters and digraphs as entries: dev 80 rows,
`lang` 90.0%, PER 8.0%, broad 23.8% before the tone list and 28.7% with it (seen part 22.6 → 28.3%, unseen part 25.9 → 29.6%). Nine words of the list are among them, all nine with the same tones.

The tones are those of the Wikidata lexemes (CC0) that give one pattern for the word and no other frequent word is spelled alike (`akwa`, `isi`, `aka`, `ime`,
`eze` are left out for that, `nke` because its single entry could not be confirmed); in them an unmarked vowel beside marked ones is high, which the comparison bears out. The numbers follow Chan's list;
above ten they keep the tones of the single words. `otu` "one" (also òtù "group") and `na` (also a preposition with high tone in other descriptions) have a second tone pattern: the usual word is read.

## Known gaps

* Tone of all other words, and vowel assimilation across words.
* `n'ụlọ`: the vowel of `na` is elided in the spelling and the `n` is read with the next word.
* Numbers use the decimal count of the standard language, not checked by a native speaker.
