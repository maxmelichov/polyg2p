# Spanish (`es`, `es-419` and the countries)

Rules only (`src/es.rs`, `src/es_text.rs`), no lexicon beyond a list of foreign words (`data/es_loans.tsv`). `es` is Castilian (θ and ʎ).

## Accuracy

Word accuracy and phone errors on WikiPron's `spa_latn_ca_broad`, `tools/eval_acc.py`; the numbers are those of docs/benchmarks.tsv.

| set | words | polyg2p | phone errors | espeak-ng | phone errors |
|---|---|---|---|---|---|
| frequent words, weighted by frequency | 20,000 | 99.6% | 0.3% | 99.3% | 0.5% |
| all words | 132,191 | 97.6% | 0.3% | 97.1% | 0.4% |
| all words, coarse fold | 132,191 | 54.4% | 6.2% | 54.1% | 6.3% |

This list was the working list: the rules were written while looking at it. There is no held-out score, and none for
`es-419`. These are development figures. The list of foreign words does not follow WikiPron (see "Foreign words"). In the coarse fold both systems lose the same words, because they write ð and the list writes d.

## Notation

As espeak-ng writes Spanish: β ð ɣ between vowels, `ɛ` for a stressed e before n + consonant (gente xˈɛnte) and in other closed syllables, although Spanish has one /e/; a falling
diphthong is `eɪ aɪ oɪ`. A ü before e and i is the glide w (bilingüe, pingüino), n + y keeps both consonants after
in-, en-, con- (inyección) and is ñ in names (Catalunya).

## Latin America

`es-419` (`es-la`) differs in the sounds by two rules only: θ is s, ʎ is ʝ. What ʝ and s become in one country (Río de la Plata, the Caribbean) is not
modelled: the country codes `es-mx es-ar es-co es-cl es-pe es-ve es-uy es-cu es-do es-us es-pr es-sv es-ec es-pa es-bo es-py es-cr es-gt es-hn es-ni` have the sounds of `es-419`. They
change how numbers and `$` are read, after Unicode CLDR (`common/main/es_XX.xml`):

| | countries |
|---|---|
| `1,200` is a thousand, `3.5` tres punto cinco | es-419, mx, us, pr, pe, gt, hn, ni, pa, sv, do, cu |
| `1,200` is a decimal, `3,5` tres coma cinco | ar, bo, cl, co, ec, py, uy, ve, cr, and `es` |
| `$` is pesos | mx, ar, co, cl, uy, cu, do |
| `$` is dólares | all others and `es-419` |

`1,200.50` and `1.200,50` have one reading and are read in every code. A point before three digits (`1.500`) is a thousand everywhere, also in Mexico.
`US$`, `MXN`, `MX$`, `ARS`, `COP`, `CLP`, `PEN`, `S/`, `DOP`, `UYU`, `CUP` have their names in every code; `Bs.` is bolívares in `es-ve` and bolivianos in `es-bo`.

## Written forms

- The number agrees with the noun: una mujer, veintiuna personas, doscientas casas, quinientas mil personas (es.wikipedia "Nombres de los números en español"). The gender comes from
  the ending and short lists in `src/es_text.rs`. An adjective without a gender is passed over (200 grandes ciudades: doscientas) when it is one of about twenty in a list. Years and numbers that name (página 200, grupo 1) do not agree.
- `3er piso`, `1ro de mayo`, `2da parte`; `a. C.`, `d. C.`, `a. de C.`; `México D.F.`

## Foreign words

- Spellings that no Spanish word has are read by rule: sh is ʃ (flash), tx is ʧ (txakoli), ph f, th t, final ng ŋ, final ll l (fall), German sch ʃ (Schmidt), a double consonant is one, s + consonant
  takes an e (stop estˈop), and in words in -ing h is x, j is ʝ, ee and ea are i, oo is u, with the stress before the ending (footing fˈutiŋ). A final y after a consonant is a vowel for the
  stress (rugby rˈuɣβi). Sources: es.wikipedia "Ortografía del español", "Fonología del español", "Anglicismo".
- `data/es_loans.tsv` has 946 words and names whose reading the spelling does not give (Facebook, ballet, Mozart, Xavi), each written again in Spanish letters with its ground: the
  Spanish form an article names, a rule with its source, or `own`, the usual reading in Spain without a source. About 220 are `own`. The words come from the articles of
  es.wikipedia and from common names and brands. Nobody has checked the readings by ear.
- A plural in -s follows its singular in the list (pizzas). A word that is also a Spanish form is not in the list (lee, drones), or only with its capital
  (Time, Pete; time and pete are forms of timar and petar). So the name Lee is read as the verb.

## Limits

- Other foreign words are read by the Spanish rules (PayPal, Elliot).
- The readings of the list are those of Spain; for Latin America only θ and ʎ change.
- The accent of a respelling in the list only marks the stress, so a diphthong is written as in words without an accent: iPhone `ˈaɪfon`, like aire.

## 2027-01-01: words, short forms and loans

- *sub-* before *r* (rests on development words only).
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).

WikiPron, development words (105,673; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 97.6% | 99.5% |
| now | 97.7% | 99.5% |
