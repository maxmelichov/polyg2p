# Writing systems

What kind of writing each language of polyg2p has, what its spelling leaves out, and how much of the text a reading depends on: 1646 languages and scripts with a [rule file](languages.md) and 79 [built in](built-in-languages.md) (Western Armenian counted on its own). The kind of writing says how a language has to be built; the last column says what is missing most.

## The kinds of writing

- **Alphabets** (1530). Letters for consonants and for vowels. Spanish *casa* is `kˈasa`: four letters, four sounds. Hangul (Korean, Jejueo) is counted here: its letters are only packed into syllable blocks. So are the spellings in Arabic letters that write their vowels, such as Uyghur and Sorani Kurdish.
- **Abjads** (23). Letters for consonants and long vowels; short vowels are left out or are optional marks. Persian کرم is *kerm* (worm), *karam* (generosity) or *kerem* (cream).
- **Abugidas** (134). Every consonant letter carries a vowel of its own unless a sign changes or cancels it. Hindi क is *ka*, कि is *ki*; in राम *rām* the last *a* is written but not said.
- **Syllabaries** (8). One sign for one syllable. Cherokee Ꮳ is *tsa*, Nuosu ꀀ is *i* with a high tone.
- **Characters** (5). One sign for one word or word part, with little or no sound in it. Mandarin 行 is *xíng* (to go) or *háng* (row, firm).
- **Mixed** (25). Word signs and sound signs side by side, as in Japanese (漢字 and かな), or a language that the package reads in two kinds of script, as Plains Cree in Latin letters and in syllabics.

The kind is that of the text polyg2p reads. Akkadian or Egyptian, which it reads in the Latin transcription of the scholars, count as alphabets.

## How much context a reading needs

| | What decides the sound | What that means for the rules | Languages |
|---|---|---|---|
| 0 | The letter alone (or a fixed group of letters) decides. | Letter rules are complete. | 9 |
| 1 | The neighbouring letters or a fixed place in the word decide: *c* before *e*, stress always on the first syllable. | Letter rules with contexts are complete. | 315 |
| 2 | The whole word decides: stress by syllable weight or ending, vowel harmony, prefixes and suffixes, the dropped vowel of an abugida. | Rules over the word, with lists of endings and exceptions. | 468 |
| 3 | The spelling does not decide. It takes a dictionary, or the sentence where a spelling has two readings. | Rules give the letters and leave the rest out or guess it; a word list or a model is what helps. | 933 |

A feature that only some texts leave out (accents, macrons, glottal stops) does not count: the number is for text that writes its marks. It is worked out from what the spelling hides and from the rules of the file; it is not a measurement. A 3 does not mean that the output is mostly wrong: in 409 of these languages the letters give every consonant and vowel, and only the tone, the accent or the stress is missing.

## By kind

The score is the median of the word accuracies measured on at least 50 words ([rule files](languages.md), test words; [built-in languages](built-in-languages.md#accuracy-and-speed), all words). These scores mostly leave out stress and tone.

| Kind | Languages | Most often not shown | Context 0 / 1 / 2 / 3 | Typical score | What works |
|---|---|---|---|---|---|
| Alphabets | 1530 | stress (710), tone (483), vowel quality (237), consonant quality (226) | 9 / 290 / 428 / 803 | 94.3% (215) | Letter rules, a stress rule, and a word list for what is left. |
| Abjads | 23 | short vowels (23), long consonants (12), stress (10), vowel quality (3) | 0 / 1 / 3 / 19 | 70.0% (7) | A model that reads the sentence and puts the vowels back, then letter rules. Without a model, words need their vowel marks. |
| Abugidas | 134 | inherent vowel (53), tone (30), consonant quality (30), stress (27) | 0 / 21 / 31 / 82 | 93.1% (26) | A syllable reader, a rule for the vowel that is dropped, consonant classes for tone; for scripts without spaces a word list to find the words. |
| Syllabaries | 8 | pitch accent (5), word signs (5), vowel length (2), tone (2) | 0 / 1 / 0 / 7 | none | A table of signs. |
| Characters | 5 | word signs (5), word limits (5) | 0 / 0 / 0 / 5 | 93.7% (2) | A lexicon, a search for word limits, and the sentence for signs with two readings. |
| Mixed | 25 | vowel length (13), stress (9), pitch accent (8), long consonants (8) | 0 / 2 / 6 / 17 | 90.8% (1) | A dictionary for the word signs; one set of rules for each script. |

## By what the spelling does not show

*Always*: only a dictionary or the sentence knows it. *In part*: some texts or some words show it. *By rule*: the letters around it or its place in the word give it. *Not described*: no source says how it goes.

| Not shown | Languages | Always | In part | By rule | Not described |
|---|---|---|---|---|---|
| stress | 756 | 169 | 140 | 270 | 177 |
| tone | 521 | 410 | 87 | 20 | 4 |
| consonant quality | 266 | 48 | 39 | 179 | 0 |
| vowel length | 260 | 141 | 90 | 26 | 3 |
| vowel quality | 253 | 158 | 48 | 47 | 0 |
| glottal stop | 115 | 70 | 29 | 15 | 1 |
| nasality | 101 | 55 | 22 | 24 | 0 |
| schwa | 79 | 60 | 16 | 3 | 0 |
| unwritten vowels | 60 | 16 | 8 | 36 | 0 |
| inherent vowel | 54 | 8 | 3 | 43 | 0 |
| pitch accent | 52 | 49 | 2 | 1 | 0 |
| long consonants | 50 | 34 | 13 | 3 | 0 |
| short vowels | 37 | 18 | 19 | 0 | 0 |
| spelling not fixed | 33 | 25 | 8 | 0 | 0 |
| word limits | 22 | 22 | 0 | 0 | 0 |
| silent letters | 15 | 2 | 3 | 10 | 0 |
| word signs | 14 | 14 | 0 | 0 | 0 |
| word seams | 5 | 5 | 0 | 0 | 0 |
| tone (in part) | 3 | 3 | 0 | 0 | 0 |
| middle tone | 2 | 2 | 0 | 0 | 0 |
| tone (low) | 2 | 2 | 0 | 0 | 0 |
| - | 1 | 1 | 0 | 0 | 0 |
| e and ɛ in plain spelling | 1 | 1 | 0 | 0 | 0 |
| e and ɯ in plain spelling | 1 | 1 | 0 | 0 | 0 |
| final consonants | 1 | 1 | 0 | 0 | 0 |
| nasality (in part) | 1 | 1 | 0 | 0 | 0 |
| open and closed e o | 1 | 1 | 0 | 0 | 0 |
| open vowels outside the root | 1 | 1 | 0 | 0 | 0 |
| stress of some words | 1 | 1 | 0 | 0 | 0 |
| tense vowels and tone in the spelling of Congo and South Sudan | 1 | 1 | 0 | 0 | 0 |
| tone (stop syllables) | 1 | 1 | 0 | 0 | 0 |
| voicing | 1 | 0 | 1 | 0 | 0 |
| vowel length in plain spelling | 1 | 1 | 0 | 0 | 0 |

## Every language

*Read by* is taken from the rule file: "with stress" and "with tone" say what the output has; tone that a text does not write is not added. The hidden features come from a grammar, primer or article that was opened for the language (1449 rows) or from the rule file and its notes (262). ¹ An estimate: no source says it (14).

### Alphabets (1530)

| Language | Code | Script | Not shown by the spelling | Context | Read by | Largest gap |
|---|---|---|---|---|---|---|
| 'Auhelawa | `kud` | Latn | stress (not described) | 2 | rules | a source for the stress |
| A-Hmao | `hmd` | Latn | nothing | 1 | rules with tone | a word list; a table of the rimes |
| Abau | `aau` | Latn | consonant quality (by rule), tone (in part) | 1 | rules | a word list to measure it |
| Abaza | `abq` | Cyrl | stress (in part) | 2 | rules with stress | stress by accent class of the morphemes: a list of dominant and recessive morphemes |
| Abellen Ayta | `abp` | Latn | stress, glottal stop, schwa | 3 | rules with stress | a word list with stress, the glottal stop and ə |
| Abidji | `abi` | Latn | tone (low) | 2 | rules with tone | a word list with tone |
| Abkhaz | `ab` | Cyrl | stress | 3 | rules with stress | contrastive stress that moves inside the paradigm; a word list with stress |
| Aborlan Tagbanwa | `tbw` | Latn | stress, glottal stop | 3 | rules with stress | a word list with stress and the glottal stop |
| Acatepec Me'phaa | `tpx` | Latn | nasality, tone (in part) | 3 | rules with tone | how nasal vowels are spelled |
| Acehnese | `ace` | Latn | vowel quality (in part), nasality (in part) | 1 | rules with stress | texts without the accents lose vowels |
| Achagua | `aca` | Latn | nothing | 1 | rules with stress |  |
| Achi | `acr` | Latn | stress (by rule) | 1 | rules with stress | native numbers above 20 |
| Acholi | `ach` | Latn | tone, vowel quality, stress (in part) | 3 | rules with stress | a word list with tone and vowel quality |
| Achuar-Shiwiar | `acu` | Latn | stress, nasality | 3 | rules with stress | a word list with nasal vowels |
| Aché | `guq` | Latn | stress (not described) | 2 | rules | a page in Spanish with sounds and stress |
| Adangme | `ada` | Latn | tone, nasality (in part) | 3 | rules with tone | a word list with tone |
| Adioukrou | `adj` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Adnyamathanha | `adt` | Latn | stress, consonant quality (by rule) | 3 | rules | a word list with stress |
| Adyghe | `ady` | Cyrl | stress | 3 | rules with stress | a word list with stress |
| Adzera | `adz` | Latn | stress (by rule) | 1 | rules with stress | a word list to measure it |
| Afar | `aa` | Latn | stress (in part) | 2 | rules with stress | the accent follows gender and word class; a rule by word class |
| Afrikaans | `af` | Latn | vowel quality (by rule), stress (in part), word seams | 3 | lexicon and letter model | compounds outside the lexicon |
| Agarabi | `agd` | Latn | glottal stop, vowel quality, tone (in part) | 3 | rules | a word list with the glottal stop and vowel quality |
| Aghem | `agq` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Aghul | `agx` | Cyrl | stress (in part) | 2 | rules with stress | a word list with stress |
| Agusan Manobo | `msm` | Latn | stress, schwa, glottal stop | 3 | rules with stress | a word list with stress, ə and the glottal stop |
| Agutaynen | `agn` | Latn | schwa, vowel length (in part) | 3 | rules with stress | a list of long-vowel words |
| Aja | `ajg` | Latn | tone | 3 | rules with tone | a word list with tone |
| Ajyíninka Apurucayali | `cpc` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Akan | `ak` | Latn | tone, vowel quality | 3 | rules | a word list with tone and vowel quality |
| Akatek | `knj` | Latn | stress (by rule) | 1 | rules with stress | native numbers above 380 |
| Akkadian | `akk` | Latn | stress (by rule), long consonants (in part), vowel length (in part) | 1 | rules with stress | number words |
| Akoose | `bss` | Latn | tone (in part) | 2 | rules with tone |  |
| Alacatlatzala Mixtec | `mim` | Latn | nasality (by rule), stress (not described) | 3 | rules with tone | a word list to measure it |
| Albanian | `sq` | Latn | stress (in part) | 2 | rules with stress | words with odd stress |
| Alekano | `gah` | Latn | tone | 3 | rules | a word list with tone |
| Aleut | `ale` | Latn, Cyrl | vowel length, stress | 3 | rules with stress | a word list with vowel length and stress |
| Algonquin | `alq` | Latn | vowel length (in part), nasality | 3 | rules with stress | a word list with nasal vowels |
| Alutor | `alr` | Cyrl | stress (by rule) | 2 | rules with stress | long vowels in running spelling |
| Alyawarr | `aly` | Latn | nothing | 2 | rules with stress | a word list to measure it |
| Amahuaca | `amc` | Latn | tone | 3 | rules with tone | a word list with tone |
| Amanab | `amn` | Latn | consonant quality (by rule) | 1 | rules | a word list to measure it |
| Amarakaeri | `amr` | Latn | stress (by rule) | 1 | rules with stress | official alphabet checked against texts |
| Amarasi | `aaz` | Latn | vowel quality (by rule), glottal stop (by rule) | 2 | rules with stress | a word list to measure it |
| Ambai | `amk` | Latn | consonant quality (by rule) | 2 | rules with stress | a word list to measure it |
| Ambo-Pasco Quechua | `qva` | Latn | stress (by rule), vowel length (in part) | 2 | rules with stress | a source for ch’ and 100 |
| Ambonese Malay | `abs` | Latn | stress (not described) | 2 | rules | a decision whether there is word stress |
| Ambulas ¹ | `abt` | Latn | stress (by rule) | 2 | rules | a word list to measure it |
| Amele | `aey` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Amis | `ami` | Latn | unwritten vowels (by rule), glottal stop | 3 | rules with stress | a rule for the unwritten ə |
| Ancient Greek (Attic) | `grc` | Grek | vowel length | 3 | rules with stress | a word list with vowel length |
| Aneme Wake | `aby` | Latn | glottal stop | 3 | rules | a word list with the glottal stop |
| Angor | `agg` | Latn | stress | 3 | rules | a word list with stress |
| Anii | `blo` | Latn | tone, schwa, vowel quality | 3 | rules with tone | a word list with tone, ə and vowel quality |
| Anindilyakwa | `aoi` | Latn | stress | 3 | rules | a word list with stress |
| Anjam | `boj` | Latn | stress (not described) | 2 | rules | number words |
| Ankave | `aak` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Anmatyerr | `amx` | Latn | nothing | 2 | rules with stress | a word list to measure it |
| Anuak | `anu` | Latn | tone | 3 | rules | a word list with tone |
| Anufo | `cko` | Latn | tone | 3 | rules with tone | a word list with tone |
| Anuki | `aui` | Latn | glottal stop | 3 | rules with stress | a word list with the glottal stop |
| Anyin | `any` | Latn | tone (in part) | 1 | rules with tone | tone of most words |
| Ao Naga | `njo` | Latn | tone, glottal stop | 3 | rules | a word list with tone and the glottal stop |
| Apma | `app` | Latn | consonant quality (in part), stress (by rule) | 2 | rules with stress | a word list to measure it |
| Apurinã | `apu` | Latn | stress, vowel quality, consonant quality (in part) | 3 | rules | a word list with vowel quality |
| Arabela | `arl` | Latn | stress (by rule), nasality (in part) | 2 | rules with stress | a word list to measure it |
| Aragonese | `an` | Latn | nothing | 2 | rules with stress | stress of words written without an accent in older spellings |
| Araona | `aro` | Latn | stress (by rule) | 1 | rules with stress | a source for the stress |
| Arapaho | `arp` | Latn | nothing | 1 | rules with tone | a word list to measure it |
| Arbëresh | `aae` | Latn | stress of some words | 1 | rules with stress | a word list with stress |
| Aringa | `luc` | Latn | nothing | 1 | rules with tone | number words |
| Armenian (Eastern) | `hy` | Armn | unwritten vowels (by rule), stress (by rule) | 2 | rules with stress | the unwritten ə in compounds |
| Armenian (Western) | `hyw` | Armn | unwritten vowels (by rule), stress (by rule) | 2 | rules with stress | the unwritten ə in compounds |
| Aromanian | `rup` | Latn | stress | 3 | rules with stress | a word list with stress |
| Arosi | `aia` | Latn | stress (in part) | 2 | rules | a word list to measure it |
| Arpitan | `frp` | Latn | stress (by rule), spelling not fixed | 2 | rules with stress | a value for each dialect |
| Arpitan (ORB spelling) | `frp-orb` | Latn | stress (by rule), silent letters (by rule) | 2 | rules with stress | one value for each letter although the dialects differ |
| Asháninka | `cni` | Latn | stress (by rule) | 2 | rules with stress | a word list with stress |
| Ashéninka (Pichis) | `cpu` | Latn | stress (by rule) | 2 | rules with stress | a word list to measure it |
| Ashéninka Pajonal | `cjo` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Ashéninka Perené | `prq` | Latn | stress (not described) | 2 | rules with stress | a word list to measure it |
| Asturian | `ast` | Latn | stress (by rule) | 2 | rules with stress |  |
| Asu | `asa` | Latn | tone | 3 | rules with stress | a word list with tone |
| Atayal | `tay` | Latn | unwritten vowels (by rule) | 2 | rules with stress | other dialects |
| Atikamekw | `atj` | Latn | vowel length (in part), long consonants | 3 | rules | a word list with length and strong consonants |
| Atong | `aot` | Latn | nothing | 1 | rules |  |
| Attié | `ati` | Latn | tone (in part) | 1 | rules with tone | number words in the spelling |
| Au | `avt` | Latn | stress | 3 | rules | a word list with stress |
| Avar | `av` | Cyrl | stress, long consonants (in part) | 3 | rules with stress | a word list with stress |
| Avestan | `ae` | Latn, Avst | stress (not described) | 2 | rules | a source for the stress |
| Avokaya ¹ | `avu` | Latn | not known | 0 | rules with tone | a word list to measure it |
| Awa | `awb` | Latn | tone | 3 | rules with tone | a word list with tone |
| Awa Pit | `kwi` | Latn | nothing | 1 | rules | j by town (ɬ h x) |
| Awabakal | `awk` | Latn | vowel quality (in part), stress (in part) | 2 | rules with stress | a word list to measure it |
| Awajún | `agr` | Latn | stress, nasality (in part) | 3 | rules with stress | a word list with stress |
| Awakateko | `agu` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Awara | `awx` | Latn | stress (in part), consonant quality (by rule) | 2 | rules with stress | a word list with stress |
| Ayacucho Quechua | `quy` | Latn | stress (by rule), vowel quality (by rule) | 2 | rules with stress |  |
| Ayautla Mazatec | `vmy` | Latn | tone | 3 | rules with tone | a word list with tone |
| Ayizo | `ayb` | Latn | tone (in part) | 1 | rules with tone | number words; a source for the nasal vowels |
| Aymara | `ay` | Latn | stress (by rule), unwritten vowels | 3 | rules with stress | loss of vowels inside a phrase |
| Ayoreo | `ayo` | Latn | nasality (in part) | 2 | rules with stress | a word list with stress |
| Ayutla Mixtec | `miy` | Latn | tone (in part) | 1 | rules with tone | value of the diaeresis |
| Azerbaijani | `az` | Latn | stress (in part) | 2 | rules with stress | loans |
| Azerbaijani (Cyrillic) | `az-cyrl` | Cyrl | stress (not described) | 2 | rules into the spelling of `az` |  |
| Baatonum | `bba` | Latn | tone, nasality (in part) | 3 | rules with tone | a word list with tone |
| Bactrian | `xbc` | Grek | vowel length, consonant quality (by rule) | 3 | rules | a word list with vowel length |
| Bade | `bde` | Latn | tone, vowel length | 3 | rules | a text; a word list |
| Bafia | `ksf` | Latn | tone (in part) | 1 | rules with tone | the spelling guide |
| Bafut | `bfd` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Bagirmi Fulfulde | `fui` | Latn | - | 0 | rules | a list of numbers |
| Bahnar | `bdq` | Latn | nothing | 1 | rules with stress | the value of ƀ |
| Baikeno | `bkx` | Latn | vowel quality (by rule), glottal stop (by rule) | 2 | rules with stress | a word list to measure it |
| Bakairi | `bkq` | Latn | vowel quality | 3 | rules with stress | a word list with vowel quality |
| Bakumpai | `bkr` | Latn | stress (not described), glottal stop (not described) | 2 | rules | a source for stress and final glottal stop |
| Balanta-Ganja | `bjt` | Latn | tone, vowel quality (in part) | 3 | rules | a word list with tone |
| Balantak | `blz` | Latn | stress (by rule) | 2 | rules with stress | a word list to measure it |
| Balinese | `ban` | Latn | schwa (in part), stress (by rule) | 1 | rules with stress | the prefixes ma- pa- da- with a or ə |
| Balkan Romani | `rmn` | Latn | stress (by rule) | 2 | rules with stress | stress of loans |
| Bambalang | `bmo` | Latn | nasality, vowel quality | 3 | rules with tone |  |
| Bambam | `ptu` | Latn | consonant quality (in part), glottal stop (in part) | 2 | rules with stress | a word list to measure it |
| Bambara | `bm` | Latn | tone, consonant quality (by rule) | 3 | rules | a word list with tone |
| Bamum | `bax` | Latn | tone (in part) | 1 | rules with tone | readings of the Bamum script |
| Bana | `bcw` | Latn | tone | 3 | rules with tone | a word list with tone |
| Bandi | `bza` | Latn | tone (in part) | 0 | rules with tone | number words above the sources |
| Bangka Malay | `mfb` | Latn | vowel quality | 2 | rules | a word list; 0 and 12 to 19 |
| Banjarese | `bjn` | Latn | stress (in part) | 2 | rules with stress | the endings that take the stress |
| Bantoanon | `bno` | Latn | stress | 3 | rules with stress | a word list with stress |
| Baoulé | `bci` | Latn | tone, nasality (by rule) | 3 | rules with tone | a word list with tone |
| Barai | `bbb` | Latn | pitch accent | 3 | rules | a word list with accent |
| Barasana | `bsn` | Latn | tone, stress, nasality | 3 | rules | a word list with tone and nasal vowels |
| Bargam | `mlp` | Latn | consonant quality (by rule) | 2 | rules with stress | exceptions to the stress rule |
| Bari | `bfa` | Latn | tone, vowel quality | 3 | rules | a word list with tone and vowel quality |
| Bariai | `bch` | Latn | stress | 3 | rules | a word list with stress |
| Barngarla | `bjb` | Latn | consonant quality (in part) | 1 | rules with stress | number words |
| Barok ¹ | `bjk` | Latn | not known | 1 | rules with stress | a word list to measure it |
| Baruga | `bjz` | Latn | nothing | 1 | rules with stress | number words |
| Baruya | `byr` | Latn | pitch accent | 3 | rules | a word list with accent |
| Barwe | `bwg` | Latn | nothing | 1 | rules with stress | a word list; number words |
| Basaa | `bas` | Latn | tone (in part), consonant quality (by rule) | 2 | rules with tone | a word list with tone for text without marks |
| Bashkir | `ba` | Cyrl | vowel quality (by rule), consonant quality (by rule), stress (by rule) | 2 | rules with stress |  |
| Basque | `eu` | Latn | stress | 3 | rules with stress | a word list with stress |
| Bassa | `bsq` | Latn, Bass | tone, nasality, vowel quality | 3 | rules with tone | a word list with tone, nasal vowels and vowel quality |
| Bassari | `bsc` | Latn | vowel quality | 3 | rules | a word list with vowel quality |
| Batad Ifugao | `ifb` | Latn | schwa, vowel length (in part) | 3 | rules with stress | texts with macrons |
| Bats | `bbl` | Geor | stress (by rule), vowel quality | 3 | rules with stress | a word list with vowel quality |
| Bavarian | `bar` | Latn | vowel length, spelling not fixed | 3 | rules with stress | a word list with vowel length |
| Bedjond | `bjv` | Latn | tone, nasality (in part) | 3 | rules | a word list with tone |
| Beja | `bej` | Latn | pitch accent | 3 | rules | a word list with accent |
| Belarusian | `be` | Cyrl | stress, consonant quality (by rule) | 3 | rules with stress model | stress of forms the model misses |
| Belize Kriol | `bzj` | Latn | stress (not described), unwritten vowels (in part) | 2 | rules | a source for the stress |
| Bemba | `bem` | Latn | tone, vowel length, consonant quality (by rule) | 3 | rules | a word list with tone and vowel length |
| Bena | `bez` | Latn | tone, vowel length | 3 | rules | a page that opens on sounds |
| Benabena | `bef` | Latn | stress (not described), tone | 3 | rules | a word list with tone |
| Berom | `bom` | Latn | tone, vowel length | 3 | rules | a word list with tone |
| Betawi | `bew` | Latn | schwa (in part), stress (not described) | 2 | rules | a source for the stress; texts that write every e alike |
| Biali | `beh` | Latn | voicing (in part), vowel quality | 3 | rules with tone | a description of the sound rules |
| Biangai | `big` | Latn | stress (not described) | 2 | rules | stress marks by stem |
| Bimoba | `bim` | Latn | tone, nasality | 3 | rules with tone | a word list with tone and nasal vowels |
| Binandere | `bhg` | Latn | nasality, stress (not described) | 3 | rules | a word list with nasal vowels |
| Bine | `bon` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Bininj Kunwok | `gup` | Latn | stress | 3 | rules | a word list with stress |
| Binukid | `bkd` | Latn | glottal stop (in part) | 2 | rules with stress | number words |
| Binumarien | `bjr` | Latn | tone | 3 | rules with tone | a word list with tone |
| Bislama | `bis` | Latn | stress (in part) | 2 | rules with stress | a word list for loans with stress elsewhere |
| Bissa | `bib` | Latn | tone | 3 | rules with tone | a word list with tone |
| Blackfoot | `bla` | Latn | nothing | 2 | rules with stress | syllabics and the 1890 Gospel spelling are not read |
| Blagar | `beu` | Latn | glottal stop (in part), stress | 3 | rules | a word list with stress |
| Blin | `byn` | Latn | unwritten vowels (by rule), long consonants, stress (not described) | 3 | rules | a source for the accent and for doubling |
| Boko | `bqc` | Latn | tone (in part) | 1 | rules with tone |  |
| Bokobaru | `bus` | Latn | tone | 3 | rules with tone | a word list with tone |
| Bola ¹ | `bnp` | Latn | not known | 1 | rules | a source for the stress |
| Bole | `bol` | Latn | vowel length, tone | 3 | rules with tone | a word list with vowel length and tone |
| Bolinao | `smk` | Latn | stress, schwa | 3 | rules with stress | a word list with stress and ə |
| Bomu | `bmq` | Latn | tone | 3 | rules with tone | any description of the sounds |
| Bora | `boa` | Latn | vowel quality (by rule) | 1 | rules with tone | numbers in the spelling |
| Border Guna | `kvn` | Latn | vowel length, stress (by rule), consonant quality (by rule) | 3 | rules with stress | value of zh in the Border spelling |
| Borgu Fulfulde ¹ | `fue` | Latn | not known | 1 | rules | number words |
| Borong | `ksr` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Bororo | `bor` | Latn | vowel quality (in part), consonant quality (by rule) | 1 | rules with stress | a word list to measure it |
| Bosnian | `bs` | Latn | stress, vowel length, pitch accent | 3 | rules with stress list | accent of words outside the list |
| Botolan Sambal | `sbl` | Latn | stress, vowel length, schwa | 3 | rules with stress | a word list with stress, vowel length and ə |
| Bouna Kulango | `nku` | Latn | tone, nasality, consonant quality (by rule) | 3 | rules with tone | a word list with tone and nasal vowels |
| Bouyei | `pcc` | Latn | nothing | 1 | rules with tone | number words above 100 from a second source |
| Brahui | `brh` | Latn | stress (by rule), short vowels (in part) | 2 | rules with stress | a word list for the Arabic letters |
| Breton | `br` | Latn | stress (by rule), vowel length (by rule), consonant quality (by rule) | 1 | rules with stress |  |
| Bribri | `bzd` | Latn | nasality, stress (not described) | 3 | rules with tone | a word list with nasal vowels |
| Brooke's Point Palawano | `plw` | Latn | stress (not described), glottal stop | 3 | rules with stress |  |
| Brunei Malay | `kxd` | Latn | glottal stop, stress (not described) | 3 | rules | a word list with the glottal stop |
| Bughotu | `bgt` | Latn | consonant quality (by rule) | 1 | rules | a word list to measure it |
| Buginese | `bug` | Latn | schwa (in part), stress (by rule) | 1 | rules with stress | measured words |
| Buhi'non Bikol | `ubl` | Latn | stress | 2 | rules | a word list with stress |
| Bukawa | `buk` | Latn | tone, nasality, stress (in part) | 3 | rules with stress and tone | a word list with tone and nasal vowels |
| Bukusu | `bxk` | Latn | tone, vowel length | 3 | rules | a word list with tone and vowel length |
| Bulgarian | `bg` | Cyrl | stress, vowel quality (by rule) | 3 | rules with stress list | stress of words outside the list |
| Buli | `bwu` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Bulu | `bum` | Latn | tone, spelling not fixed | 3 | rules with tone | a word list with tone |
| Bunama | `bdd` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Bura-Pabir | `bwr` | Latn | tone | 3 | rules | a letter table; a text |
| Burarra | `bvr` | Latn | stress | 3 | rules | a word list with stress |
| Burunge | `bds` | Latn | tone, vowel length (by rule), glottal stop (by rule) | 3 | rules with tone | a word list with tone |
| Buryat | `bua` | Cyrl | stress (in part), short vowels (in part) | 2 | rules with stress | a source for э after ү in later syllables |
| Busa | `bqp` | Latn | nothing | 1 | rules with tone | a word list to measure it |
| Bushi | `buc` | Latn | stress (by rule), consonant quality (by rule) | 2 | rules with stress | a source for the stress |
| Bwaidoka | `bwd` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Byzantine Greek (10th century) | `grc-byz` | Grek | nothing | 1 | rules with stress | a word for 0 |
| Cacua | `cbv` | Latn | tone, nasality | 3 | rules | meaning of the acute |
| Caddo | `cad` | Latn | vowel quality (by rule), tone (in part) | 1 | rules with tone | value of e and o |
| Cajamarca Quechua | `qvc` | Latn | stress (by rule), vowel length (in part) | 2 | rules with stress | a source for 100 |
| Calamian Tagbanwa | `tbk` | Latn | nothing | 2 | rules with stress | number words |
| Cameroon Mambila | `mcu` | Latn | tone, vowel quality (in part) | 3 | rules with tone | which e is ɛ |
| Candoshi-Shapra | `cbu` | Latn | stress (not described) | 2 | rules with stress | a stated value for j |
| Canela | `ram` | Latn | vowel length (in part), unwritten vowels (by rule), nasality | 3 | rules with stress | a word list with nasal vowels |
| Cape Verdean Creole | `kea` | Latn | stress (in part), nasality (by rule) | 2 | rules with stress | verbs with final stress |
| Capiznon | `cps` | Latn | stress (not described), glottal stop | 3 | rules with stress | a word list with the glottal stop |
| Caquinte | `cot` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Carapana | `cbc` | Latn | tone | 3 | rules with tone | a word list with tone |
| Caribbean Hindustani | `hns` | Latn | consonant quality (in part), nasality | 3 | rules | a word list with nasal vowels |
| Caribbean Javanese | `jvn` | Latn | schwa, consonant quality (by rule) | 3 | rules with stress; word list | a word list with ə |
| Carpathian Romani | `rmc` | Latn | stress (by rule) | 2 | rules with stress | stated stress rule and final devoicing |
| Cashinahua | `cbs` | Latn | consonant quality (by rule), stress, glottal stop (by rule) | 3 | rules with stress | a word list with stress |
| Casiguran Dumagat Agta | `dgc` | Latn | stress (in part), glottal stop, schwa | 3 | rules with stress | a word list with the glottal stop and ə |
| Catalan | `ca` | Latn | vowel quality, stress (by rule) | 3 | rules with stress and word list | open and closed e o outside the list |
| Cavineña | `cav` | Latn | consonant quality (by rule) | 1 | rules | a source for the stress |
| Cebaara Senoufo | `sef` | Latn | tone (in part) | 1 | rules with tone | running text |
| Cebuano | `ceb` | Latn | stress, glottal stop | 3 | rules with stress | stress of words outside the list |
| Central Atlas Tamazight | `tzm` | Tfng | schwa, consonant quality (by rule) | 3 | rules |  |
| Central Bai | `bca` | Latn | nothing | 1 | rules with tone | a text to read it on |
| Central Bikol | `bcl` | Latn | stress (in part), glottal stop (in part) | 3 | rules with stress | words outside the root list; reduplicated roots; infixes |
| Central Bontok | `lbk` | Latn | stress | 3 | rules with stress | a word list with stress |
| Central Cagayan Agta | `agt` | Latn | schwa (in part), stress (not described) | 2 | rules with stress | check of ã in texts |
| Central Huasteca Nahuatl | `nch` | Latn | vowel length, consonant quality (by rule) | 3 | rules with stress | long vowels |
| Central Mazahua | `maz` | Latn | tone, stress | 3 | rules | a word list with tone |
| Central Melanau | `mel` | Latn | vowel quality (in part) | 2 | rules | a word list |
| Central Nahuatl | `nhn` | Latn | vowel length | 3 | rules with stress | a word list with vowel length |
| Central Sama | `sml` | Latn | nothing | 2 | rules with stress | a list of loans |
| Central Tarahumara | `tar` | Latn | nothing | 1 | rules with stress | a word list |
| Central Tunebo | `tuf` | Latn | tone | 3 | rules with stress | a word list with tone |
| Central Yup'ik | `esu` | Latn | long consonants (by rule) | 1 | rules with stress | exceptions before inflection |
| Central-Eastern Niger Fulfulde | `fuq` | Latn | nothing | 1 | rules | central number words |
| Cerma | `cme` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Ch'ol | `ctu` | Latn | nothing | 1 | rules with stress | the letter Ti of the old spelling |
| Ch'orti' | `caa` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Cha'palaa | `cbi` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Chamacoco | `ceg` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Chamorro | `ch` | Latn | vowel quality (in part), stress (by rule) | 1 | rules with stress | texts that write a for å |
| Chavacano | `cbk` | Latn | stress (in part), glottal stop | 3 | rules with stress; word list | a word list with the glottal stop |
| Chechen | `ce` | Cyrl | vowel length, vowel quality, nasality (by rule) | 3 | rules with stress | a word list with length and diphthongs |
| Cherepon | `cpn` | Latn | vowel quality (by rule), tone | 3 | rules | a word list |
| Cheyenne | `chy` | Latn | nothing | 2 | rules with tone | the pitch rules (raised high) are not applied |
| Chibcha | `chb` | Latn | stress (not described), consonant quality (by rule) | 2 | rules | a source for the stress |
| Chichewa | `ny` | Latn | tone, stress (by rule) | 3 | rules with stress | a word list with tone |
| Chichicapan Zapotec | `zpv` | Latn | tone, schwa | 3 | rules | a word list with tone and ə |
| Chickasaw | `cic` | Latn | pitch accent, vowel length (by rule) | 3 | rules with stress | a word list with accent |
| Chiga | `cgg` | Latn | tone, vowel length (by rule) | 3 | rules | a word list with tone |
| Chilcotin | `clc` | Latn | tone | 3 | rules | a word list with tone |
| Chimborazo Kichwa | `qug` | Latn | consonant quality (by rule) | 2 | rules with stress | a list of the words with ph th kh |
| Chipewyan | `chp` | Latn | nothing | 1 | rules with tone | joints of numbers 31 to 99 confirmed |
| Chiquitano | `cax` | Latn | stress, spelling not fixed | 3 | rules with stress | a word list with stress |
| Chiripá | `nhd` | Latn | nasality (by rule), stress (by rule) | 2 | rules with stress | number words from 5 |
| Choctaw | `cho` | Latn | vowel length, nasality, pitch accent | 3 | rules with stress | a word list with vowel length, nasal vowels and accent |
| Chokwe | `cjk` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Chopi | `cce` | Latn | tone | 3 | rules with tone | a word list with tone |
| Chru | `cje` | Latn | stress (not described) | 2 | rules with tone | a source for the stress |
| Chuanqiandian Miao | `cqd` | Latn | tone (in part) | 3 | rules with tone | a word list to measure it; the change of tone in compounds |
| Chuave | `cjv` | Latn | stress, vowel length (by rule) | 3 | rules | a word list with stress |
| Chuj | `cac` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Chukchi | `ckt` | Cyrl | stress (by rule) | 2 | rules with stress | a list of suffixes to find the stem |
| Chumburung | `ncu` | Latn | tone | 3 | rules with tone | a word list with tone |
| Chuukese | `chk` | Latn | vowel quality (in part), stress (not described) | 2 | rules | 300 to 900 and the stress |
| Chuvash | `cv` | Cyrl | consonant quality (by rule), stress (by rule) | 2 | rules with stress | a word list of loans |
| Chuwabu | `chw` | Latn | tone | 3 | rules | a word list with tone |
| Chácobo | `cao` | Latn | tone | 3 | rules with stress | a word list with tone |
| Cia-Cia | `cia` | Latn | nothing | 1 | rules with stress | a word list |
| Classical Armenian | `xcl` | Armn | unwritten vowels | 3 | rules with stress | schwa in some clusters |
| Classical Mongolian | `cmg` | Latn, Mong | vowel quality, vowel length, consonant quality | 3 | rules with stress | a word list with vowel quality and vowel length |
| Classical Nahuatl | `nci` | Latn | vowel length, glottal stop (in part), consonant quality (in part) | 3 | rules with stress | a word list with vowel length |
| Cofán | `con-new` | Latn | stress (in part) | 2 | rules with stress | a word list to measure it |
| Cofán (Borman spelling) | `con-old` | Latn | stress (in part) | 2 | rules with stress | a word list to measure it |
| Comaltepec Chinantec | `cco` | Latn | tone (not described) | 2 | rules | which mark is which tone |
| Cook Islands Māori | `rar` | Latn | vowel length, glottal stop | 3 | rules with stress | a word list with vowel length and the glottal stop |
| Coptic (Bohairic, church) | `cop` | Copt | word signs, stress (in part) | 3 | rules with stress | a list of the Greek words of the liturgy |
| Cornish | `cor` | Latn | vowel length (in part) | 1 | rules with stress | a word list labelled by variety |
| Corsican | `co` | Latn | vowel quality, stress (in part), consonant quality (by rule) | 3 | rules with stress | a word list with vowel quality |
| Cotabato Manobo | `mta` | Latn | glottal stop (in part), vowel quality (by rule) | 2 | rules with stress | allophones checked by ear or list |
| Crimean Tatar | `crh` | Latn | stress (by rule) | 2 | rules with stress | telling verb from noun before -mız |
| Crimean Tatar (Cyrillic) | `crh-cyrl` | Cyrl | vowel quality, stress (by rule) | 3 | rules with stress | a list of words with ö ü |
| Croatian | `hr` | Latn | stress, vowel length, pitch accent | 3 | rules with stress list | accent of words outside the list |
| Cubeo | `cub` | Latn | nasality | 3 | rules with stress | a word list with nasal vowels |
| Cuiba | `cui` | Latn | nothing | 1 | rules | a word list to measure it |
| Culina | `cul` | Latn | stress | 3 | rules | a word list with stress |
| Czech | `cs` | Latn | stress (by rule), consonant quality (by rule) | 1 | rules with stress | soft or hard di ti ni in loans |
| Daai Chin | `dao` | Latn | tone, consonant quality (by rule), word limits | 3 | rules | a word list with tone |
| Dadibi | `mps` | Latn | tone, nasality (in part), consonant quality (by rule) | 3 | rules | a word list with tone |
| Daga | `dgz` | Latn | stress, glottal stop | 3 | rules | a word list with stress and the glottal stop |
| Dagaare | `dga` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Dagbani | `dag` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Dakota | `dak` | Latn | stress (in part) | 2 | rules with stress | a word list with stress for texts without accents |
| Dalmatian (Vegliote) | `dlm` | Latn | stress (by rule), consonant quality (by rule) | 2 | rules with stress | a word list with stress |
| Dan | `dnj` | Latn | nothing | 2 | rules with tone | values of the signs ‑ ꞊ in the older spellings |
| Dangaléat | `daa` | Latn | tone | 3 | rules | a word list with tone |
| Danish | `da` | Latn | vowel quality, stress, silent letters, pitch accent | 3 | lexicon and letter model | compounds outside the lexicon |
| Dargwa | `dar` | Cyrl | stress (by rule), long consonants | 3 | rules with stress | a word list with long consonants |
| Dazaga | `dzg` | Latn | tone | 3 | rules | a word list with tone |
| Dedua | `ded` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Dela-Oenale | `row` | Latn | stress (in part), consonant quality (by rule), vowel quality (by rule), glottal stop (by rule) | 2 | rules with stress | a word list to measure it |
| Dendi | `ddn` | Latn | tone, vowel length, nasality (in part) | 3 | rules with tone | a word list with tone and vowel length |
| Desano | `des` | Latn | tone, stress, nasality | 3 | rules with tone | a word list with tone and nasal vowels |
| Dhao | `nfa` | Latn | glottal stop, consonant quality (by rule), long consonants | 3 | rules with stress | a word list with the glottal stop and long consonants |
| Dhaŋu-Djaŋu | `dhg` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Dhuwal | `dwu` | Latn | stress (not described) | 2 | rules | a longer text; a source for the stress |
| Dhuwaya | `dwy` | Latn | stress | 3 | rules | a word list with stress |
| Dibabawon Manobo | `mbd` | Latn | stress (not described), schwa | 3 | rules with stress | a word list with ə |
| Dieri | `dif` | Latn | consonant quality (by rule) | 1 | rules with stress | a word list to measure it |
| Digo | `dig` | Latn | nasality, consonant quality (by rule) | 3 | rules | a word list with nasal vowels |
| Dimasa | `dis` | Latn | tone | 3 | rules | a word list with tone |
| Dinka | `din` | Latn | tone, vowel length, vowel quality | 3 | rules | a word list with tone, vowel length and vowel quality |
| Ditammari | `tbz` | Latn | tone (in part) | 1 | rules with tone | what the unmarked tone is |
| Djambarrpuyŋu | `djr` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Djimini Senoufo | `dyi` | Latn | tone | 3 | rules with tone | a word list with tone |
| Djinang | `dji` | Latn | stress | 3 | rules | a word list with stress |
| Dobu | `dob` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Dongxiang | `sce` | Latn | stress (by rule) | 1 | rules with stress | a word list to measure it |
| Doromu-Koki | `kqc` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Drung | `duu` | Latn | tone | 3 | rules | a word list with tone |
| Duala | `dua` | Latn | tone (in part), consonant quality (by rule) | 2 | rules with tone |  |
| Dungan | `dng` | Cyrl | tone | 3 | rules with tone | a word list with tone |
| Dutch | `nl` | Latn | stress (in part), vowel quality (by rule), word seams | 3 | rules with stress and word lists | the seam of compounds |
| Dyula | `dyu` | Latn | tone | 3 | rules | a word list with tone; written tone is dropped |
| Dza | `jen` | Latn | tone, vowel quality, consonant quality | 3 | rules with tone | a word list with tone and breathy vowels |
| East Ambae | `omb` | Latn | silent letters (in part) | 2 | rules with stress | when the last vowel is dropped |
| East Frisian Low Saxon | `frs` | Latn | vowel quality, vowel length, stress | 3 | rules | a word list with vowel quality and vowel length |
| East Futunan | `fud` | Latn | stress, vowel length (in part), glottal stop (in part) | 3 | rules | a source for the stress; a larger word list with vowel length |
| East Kewa | `kjs` | Latn | tone, stress | 3 | rules | a word list with tone |
| Eastern Arrernte | `aer` | Latn | nothing | 2 | rules with stress | a word list to measure it |
| Eastern Highland Otomi | `otm` | Latn | tone, stress, nasality | 3 | rules with tone | a word list with tone and nasal vowels |
| Eastern Huasteca Nahuatl | `nhe` | Latn | vowel length, glottal stop | 3 | rules with stress | a word list with vowel length and the glottal stop |
| Eastern Karaboro | `xrb` | Latn | tone, schwa | 3 | rules with tone | where e is ə |
| Eastern Maninkakan | `emk` | Latn | tone | 3 | rules | a word list with tone |
| Eastern Maroon Creole | `djk` | Latn | tone | 3 | rules with tone | a word list with tone |
| Ebira | `igb` | Latn | tone | 3 | rules | a word list with tone |
| Ebrié | `ebr` | Latn | nothing | 1 | rules with tone | number words |
| Ecclesiastical Latin | `la-eccl` | Latn | stress (by rule) | 2 | rules with stress | stress where the text has no length marks |
| Edo | `bin` | Latn | tone | 3 | rules | a word list with tone |
| Efik | `efi` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Egyptian | `egy` | Latn | short vowels, stress (not described) | 3 | rules | number words |
| Ejagham | `etu` | Latn | nothing | 1 | rules with tone | a page that pairs letters and sounds |
| El Nayar Cora | `crn` | Latn | tone, consonant quality (by rule) | 3 | rules with stress | a word list with tone |
| Emilian | `egl` | Latn | nothing | 2 | rules with stress | other towns than Bologna |
| Ende | `end` | Latn | stress | 2 | rules | a source on stress |
| Enga | `enq` | Latn | tone | 3 | rules with tone | a word list with tone |
| English | `en` | Latn | vowel quality, stress, silent letters | 3 | lexicon, sentence model and letter model for unknown words | names and words outside the lexicon |
| Enlhet | `enl` | Latn | stress (not described), vowel length (in part) | 2 | rules | a way to tell the older spelling from the new |
| Epena | `sja` | Latn | tone, nasality | 3 | rules with tone | a word list with tone and nasal vowels |
| Erzya | `myv` | Cyrl | nothing | 1 | rules with stress |  |
| Esan | `ish` | Latn | tone | 3 | rules with tone | a word list with tone |
| Ese (Managalasi) | `mcq` | Latn | stress, consonant quality (by rule) | 3 | rules with stress | a word list with stress |
| Ese Ejja | `ese` | Latn | stress (by rule), consonant quality (by rule) | 2 | rules | a separate file for the spelling of Peru |
| Esperanto | `eo` | Latn | stress (by rule) | 1 | rules with stress |  |
| Estonian | `et` | Latn | vowel length (in part), long consonants, consonant quality | 3 | rules with stress | third length and soft consonants by word |
| Etruscan | `ett` | Latn, Ital | vowel length (not described), unwritten vowels | 3 | rules with stress | number words |
| Even | `eve` | Cyrl | vowel length, stress, vowel quality | 3 | rules | a word list with vowel length, stress and vowel quality |
| Evenki | `evn` | Cyrl | vowel length, stress (in part) | 3 | rules with stress | a word list with vowel length |
| Ewage-Notu | `nou` | Latn | consonant quality (by rule), stress (not described) | 2 | rules | a description of the sounds |
| Ewe | `ee` | Latn | tone | 3 | rules with tone | a word list with tone |
| Ewondo | `ewo` | Latn | tone (in part), spelling not fixed (in part) | 2 | rules with tone |  |
| Extremaduran | `ext` | Latn | stress (by rule), spelling not fixed | 2 | rules with stress | the several spellings |
| Fala | `fax` | Latn | stress (by rule) | 2 | rules with stress | a source for the stress |
| Falam Chin | `cfm` | Latn | tone, vowel length | 3 | rules | a word list with tone and vowel length |
| Fang | `fan` | Latn | tone, spelling not fixed | 3 | rules with tone | a word list with tone |
| Farefare | `gur` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Faroese | `fo` | Latn | vowel length (by rule), vowel quality (by rule), consonant quality (by rule), stress (by rule) | 1 | rules with stress | the seam of compounds |
| Fasu | `faa` | Latn | tone, nasality | 3 | rules | a word list with tone and nasal vowels |
| Fe'fe' | `fmp` | Latn | vowel quality | 3 | rules with tone | a word list with ɛ and ɔ |
| Fiji Hindi | `hif` | Latn | consonant quality, vowel length (in part) | 3 | rules with stress | a word list with retroflex stops |
| Fijian | `fj` | Latn | vowel length (in part), stress (by rule) | 3 | rules with stress | a larger word list with macrons |
| Finnish | `fi` | Latn | stress (by rule), long consonants (in part) | 2 | rules with stress and word lists | the consonant doubled between words; compounds |
| Finnish Romani ¹ | `rmf` | Latn | not known | 1 | rules with stress | higher number words |
| Finongan | `fag` | Latn | stress (not described) | 2 | rules | number words |
| Folopa | `ppo` | Latn | tone, stress | 3 | rules | a word list with tone |
| Fon | `fon` | Latn | tone | 3 | rules with tone | a word list with tone; tone sandhi |
| Fordata | `frd` | Latn | stress (in part), vowel quality (by rule), glottal stop (by rule) | 2 | rules with stress | number words |
| Fore | `for` | Latn | pitch accent, vowel quality | 3 | rules | a word list with accent and vowel quality |
| Francisco León Zoque | `zos` | Latn | stress (in part) | 2 | rules with stress | native numbers above 139 |
| French | `fr` | Latn | silent letters (by rule), stress (by rule) | 2 | rules and word list | words with two readings (est, fils) without a sentence model in the package |
| Friulian | `fur` | Latn | vowel quality, vowel length, consonant quality (by rule) | 3 | rules with stress | a word list with vowel quality and vowel length |
| Fula | `ff` | Latn | glottal stop (by rule), stress (not described) | 2 | rules | number words by region |
| Fulah (Adlam) | `ff-adlm` | Adlm | stress (not described) | 2 | rules into the spelling of `ff` | as the Latin file |
| Fuliiru | `flr` | Latn | tone | 3 | rules | a word list with tone |
| Fur | `fvr` | Latn | nothing | 1 | rules with tone | number words |
| Ga | `gaa` | Latn | tone, nasality (in part) | 3 | rules with tone | a word list with tone |
| Gagauz | `gag` | Latn | stress (by rule), consonant quality (by rule) | 2 | rules with stress | loan words with other stress |
| Galician | `gl` | Latn | vowel quality, stress (by rule) | 3 | rules with stress | open and closed e o by word |
| Gallurese | `sdn` | Latn | open and closed e o | 1 | rules with stress | a dictionary with accents |
| Gamilaraay | `kld` | Latn | stress (by rule) | 2 | rules with stress | number words |
| Gapapaiwa | `pwg` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Garifuna | `cab` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Garo | `grt` | Latn | vowel quality | 3 | rules | the end of the verb stem |
| Garrwa | `wrk` | Latn | nothing | 2 | rules with stress | a word list to measure it |
| Gaulish | `xtg` | Latn | vowel length, stress (not described) | 3 | rules |  |
| Gayo | `gay` | Latn | schwa, vowel length, nasality | 3 | rules with stress | a word list with ə, vowel length and nasal vowels |
| Gela | `nlg` | Latn | consonant quality (by rule) | 1 | rules with stress | a word list to measure it |
| Gen | `gej` | Latn | tone | 3 | rules with tone | a word list with tone |
| Georgian | `ka` | Geor | stress (by rule) | 1 | rules with stress |  |
| German | `de` | Latn | vowel length (in part), stress (in part), word seams | 3 | lexicon, compound splitter and letter model | newer loans; compounds outside the lexicon |
| Ghayavi | `bmk` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Gheg Albanian | `aln` | Latn | vowel length, stress (in part), nasality (in part) | 3 | rules with stress | a word list with vowel length |
| Ghomala' | `bbj` | Latn | tone | 3 | rules with tone | a word list with tone |
| Gilaki | `glk` | Arab | unwritten vowels, stress, short vowels (in part) | 3 | rules with stress | a word list with stress |
| Gilbertese | `gil` | Latn | consonant quality (in part), pitch accent | 3 | rules with stress | the words that keep t before i |
| Gitonga | `toh` | Latn | tone | 3 | rules | a word list with tone |
| Goemai | `ank` | Latn | tone | 3 | rules | a word list with tone |
| Golin | `gvf` | Latn | tone, stress | 3 | rules with tone | a word list with tone |
| Gonja | `gjn` | Latn | tone | 3 | rules with tone | a word list with tone |
| Gorontalo | `gor` | Latn | consonant quality (in part), glottal stop (in part) | 1 | rules with stress | a source that ties the implosives to letters |
| Gothic | `got` | Latn, Goth | vowel length, vowel quality (by rule) | 3 | rules with stress | a word list with vowel length |
| Gourmanchéma ¹ | `gux` | Latn | tone, vowel quality | 3 | rules | a word list with tone |
| Greek | `el` | Grek | consonant quality (by rule), unwritten vowels (in part) | 1 | rules with stress | glide or full vowel in learned words |
| Green Hmong | `hnj` | Latn | tone (by rule) | 1 | rules with tone | whether speakers change more tones than they write |
| Gronings | `gos` | Latn | stress | 3 | rules | a word list with stress |
| Guadeloupean Creole | `gcf` | Latn | stress (by rule) | 1 | rules with stress | a word for a million |
| Guahibo | `guh` | Latn | stress | 3 | rules with stress | a word list with stress |
| Guajajara | `gub` | Latn | stress (by rule), consonant quality (by rule) | 1 | rules with stress |  |
| Guambiano | `gum` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Guaná | `gva` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Guarani | `gn` | Latn | nasality (by rule), stress (by rule) | 2 | rules with stress | loans |
| Guarayu | `gyr` | Latn | stress (not described), schwa (in part) | 2 | rules | a source for the stress |
| Guayabero | `guo` | Latn | stress | 3 | rules with stress | a word list with stress |
| Gude | `gde` | Latn | tone | 3 | rules | a word list with tone |
| Guerrero Amuzgo | `amu` | Latn | tone (in part) | 1 | rules with tone | a word list with tone |
| Guerrero Nahuatl | `ngu` | Latn | vowel length | 3 | rules with stress | a word list with vowel length |
| Guhu-Samane | `ghs` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Guianese Creole | `gcr` | Latn | stress (by rule) | 1 | rules with stress | number words 70 and 90 |
| Guibian Zhuang | `zgn` | Latn | nothing | 1 | rules with tone | a word list with tone values; number words |
| Guinea Kpelle | `gkp` | Latn | tone | 3 | rules with tone | a word list with tone |
| Gulay | `gvl` | Latn | tone | 3 | rules with tone | a word list with tone; a description of the sounds of Gulay |
| Gumatj | `gnn` | Latn | stress | 3 | rules | a word list with stress |
| Gumawana | `gvs` | Latn | stress (in part), vowel length | 3 | rules with stress | a word list with vowel length |
| Gun | `guw` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Gungu | `rub` | Latn | tone, vowel length (by rule), vowel quality (by rule) | 3 | rules | a word list with tone |
| Gupapuyŋu | `guf` | Latn | stress | 3 | rules | a word list with stress |
| Gurindji | `gue` | Latn | unwritten vowels (in part), consonant quality (by rule) | 1 | rules with stress | a word list to measure it |
| Guro | `goa` | Latn | nothing | 1 | rules with tone | a phonology of Guro |
| Gurr-goni | `gge` | Latn | stress | 3 | rules | a word list with stress |
| Gusii | `guz` | Latn | tone, vowel quality | 3 | rules | a word list with tone and vowel quality |
| Guugu Yimidhirr | `kky` | Latn | stress (by rule), consonant quality (by rule) | 2 | rules with stress | a word list to measure it |
| Gwahatike | `dah` | Latn | vowel length, glottal stop, stress | 3 | rules | a word list with vowel length and the glottal stop |
| Gwere | `gwr` | Latn | tone, vowel length (by rule) | 3 | rules | a word list with tone |
| Gwich'in | `gwi` | Latn | nothing | 1 | rules with tone | dialect words for the numbers (Alaska) |
| Güilá Zapotec | `ztu` | Latn | vowel quality (in part) | 1 | rules with tone | key to the colon spelling |
| Hadiyya | `hdy` | Latn | pitch accent | 3 | rules | a word for zero; a word list with the accent |
| Hadza | `hts` | Latn | tone, stress (not described), vowel length (in part) | 3 | rules with stress |  |
| Haida | `hai` | Latn | spelling not fixed (in part) | 1 | rules with stress | a way to tell the spellings apart |
| Hainyaxo Bozo | `bzx` | Latn | tone | 3 | rules | a word list with tone |
| Haitian Creole | `ht` | Latn | stress (by rule) | 1 | rules with stress | nasal vowels beside m n |
| Hakha Chin | `cnh` | Latn | tone, vowel length | 3 | rules | a word list with tone and vowel length |
| Hakka | `hak` | Latn | tone (by rule) | 1 | rules with tone | in Chinese characters: rare characters, the reading of a character outside the word list |
| Halia | `hla` | Latn | vowel length, vowel quality | 3 | rules | a word list with vowel length and vowel quality |
| Halkomelem | `hur` | Latn | stress (by rule) | 2 | rules with stress | Island and Upriver spellings |
| Hamer | `amf` | Latn | tone (in part) | 1 | rules with tone | a word for 0 |
| Hani | `hni` | Latn | nothing | 1 | rules with tone | a word list to measure it |
| Hassaniyya Arabic | `mey` | Latn | stress, consonant quality (in part), short vowels (in part) | 3 | rules | a word list with stress |
| Hausa | `ha` | Latn | tone, vowel length | 3 | rules | a word list with tone and length |
| Hawaiian | `haw` | Latn | glottal stop (in part), vowel length (in part), stress (by rule) | 3 | rules with stress | words outside the list in texts without ʻokina and kahakō |
| Hawrami | `hac` | Arab | unwritten vowels (by rule), stress | 3 | rules with stress | a source for the unwritten vowel and the stress |
| Hawu | `hvn` | Latn | schwa, long consonants | 3 | rules with stress | a word list with ə and long consonants |
| Haya | `hay` | Latn | tone | 3 | rules | a word list with tone; number words |
| Hdi | `xed` | Latn | tone, unwritten vowels, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Helong | `heg` | Latn | stress (not described), glottal stop (in part) | 2 | rules | a source for the stress |
| Herero | `her` | Latn | tone, consonant quality (by rule) | 3 | rules | a word list with tone |
| Highland Oaxaca Chontal | `chd` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Highland Popoluca | `poi` | Latn | stress | 3 | rules | a word list with stress |
| Highland Puebla Nahuatl | `azz` | Latn | vowel length, glottal stop | 3 | rules with stress | a word list with vowel length and the glottal stop |
| Highland Totonac | `tos` | Latn | vowel length, tone (in part) | 3 | rules with stress | a word list with vowel length |
| Hiligaynon | `hil` | Latn | stress (in part), glottal stop (in part) | 3 | rules with stress | words outside the root list |
| Hill Mari | `mrj` | Cyrl | stress (in part) | 2 | rules with stress | a list of exceptions to the stress rule |
| Hiri Motu | `hmo` | Latn | stress (by rule) | 2 | rules with stress | stress by the parts of the word |
| Hopi | `hop` | Latn | stress (in part), tone | 3 | rules with stress and tone | a key to the Bible spelling |
| Hote | `hot` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Huallaga Quechua | `qub` | Latn | consonant quality (by rule) | 2 | rules with stress | lowered i |
| Huamalíes Quechua | `qvh` | Latn | stress (by rule), vowel length (in part) | 2 | rules with stress | the voice of q |
| Huastec | `hus` | Latn | stress (by rule) | 2 | rules with stress | texts without accents lose length |
| Huautla Mazatec | `mau` | Latn | tone (in part), glottal stop (in part) | 1 | rules with tone | middle tone unmarked |
| Huaylas Quechua | `qwh` | Latn | stress (by rule) | 2 | rules with stress | the full stress rule |
| Huaylla Wanca Quechua | `qvw` | Latn | consonant quality (by rule) | 2 | rules with stress | a word list to measure it |
| Huehuetla Tepehua | `tee` | Latn | vowel length (in part), glottal stop | 3 | rules | a word list with the glottal stop |
| Huichol | `hch` | Latn | tone | 3 | rules with stress | a word list with tone |
| Huli | `hui` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Hungarian | `hu` | Latn | stress (by rule), consonant quality (by rule) | 1 | rules with stress | the seam of compounds |
| Hunsrik | `hrx` | Latn | vowel length (in part), stress (by rule) | 2 | rules with stress | the spellings differ |
| Iatmul | `ian` | Latn | stress (by rule) | 2 | rules with stress | a word list with stress |
| Ibaloi | `ibl` | Latn | stress, glottal stop, schwa (in part) | 3 | rules with stress | a word list with stress and the glottal stop |
| Iban | `iba` | Latn | glottal stop, schwa | 3 | rules with stress | a word list with the glottal stop and ə |
| Ibani | `iby` | Latn | tone, nasality | 3 | rules | a text; a word list with tone |
| Ibibio | `ibb` | Latn | tone, vowel quality (in part) | 3 | rules with tone | a word list with tone |
| Icelandic | `is` | Latn | vowel length (by rule), consonant quality (by rule), stress (by rule) | 1 | rules with stress; word list | the seam of compounds |
| Ido | `io` | Latn | stress (by rule) | 2 | rules with stress |  |
| Idoma | `idu` | Latn | tone | 3 | rules with tone | a word list with tone |
| Iduna | `viv` | Latn | nothing | 1 | rules | a word list to measure it |
| Ifè | `ife` | Latn | tone (in part) | 2 | rules with tone | number words |
| Igala | `igl` | Latn | tone (in part) | 1 | rules with tone | a word list with tones for text without marks |
| Igbo | `ig` | Latn | tone (in part), vowel quality (in part) | 3 | rules with tone | tone of all but 43 frequent words; vowels that merge across words |
| Igede | `ige` | Latn | tone | 3 | rules | a word list with tone |
| Ignaciano | `ign` | Latn | nothing | 2 | rules with stress |  |
| Ika | `ikk` | Latn | tone | 3 | rules with tone | the vowels ị ụ by area |
| Ikposso | `kpo` | Latn | tone | 3 | rules with tone | a word list with tone |
| Ikwerre | `ikw` | Latn | tone | 3 | rules with tone | a word list with tone |
| Ilianen Manobo | `mbi` | Latn | stress (not described), glottal stop, schwa, consonant quality (by rule) | 3 | rules with stress | a statement of the spelling |
| Ilocano | `ilo` | Latn | stress (in part) | 3 | rules with stress | words outside the root list; reduplication |
| Inabaknon | `abx` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Inari Sámi | `smn` | Latn | long consonants | 3 | rules with stress | a word list with long consonants |
| Indonesian | `id` | Latn | schwa, stress (by rule) | 3 | rules with stress and word list | e or ə in words outside the list |
| Inga ¹ | `inb` | Latn | not known | 1 | rules with stress | a word list to measure it |
| Ingrian | `izh` | Latn | unwritten vowels (in part) | 1 | rules with stress |  |
| Ingush | `inh` | Cyrl | vowel quality | 3 | rules with stress | a word list with vowel quality |
| Innu | `moe` | Latn | vowel length (in part), stress (not described), unwritten vowels | 3 | rules | a word list with length; stress and dropped vowels |
| Interlingua | `ia` | Latn | stress (in part), consonant quality (in part) | 2 | rules with stress | a list of words with stress on the third syllable from the end |
| Interlingue | `ie` | Latn | stress (by rule) | 2 | rules with stress |  |
| Interslavic | `isv` | Latn, Cyrl | stress | 3 | rules | a word list with stress |
| Ipili | `ipi` | Latn | tone (in part), stress (not described) | 2 | rules | phonology of tone and stress |
| Iraqw | `irk` | Latn | tone | 3 | rules with tone | a word list with tone |
| Irish | `ga` | Latn | vowel length (in part), unwritten vowels (by rule), silent letters (by rule), stress (by rule) | 2 | rules with stress | files for Munster and Ulster |
| Isthmus Nahuatl (Mecayapan) | `nhx` | Latn | nothing | 2 | rules with stress |  |
| Isthmus Zapotec | `zai` | Latn | tone | 3 | rules with stress | a word list with tone |
| Italian | `it` | Latn | stress (in part), vowel quality, consonant quality (in part) | 3 | rules with stress and word lists | open and closed e o and stress of words outside the lists |
| Itunyoso Triqui | `trq` | Latn | tone (in part) | 1 | rules with tone | a table of the older spelling of printed texts |
| Itzaʼ | `itz` | Latn | stress (by rule) | 1 | rules with stress | native numbers above 4 |
| Iu Mien | `ium` | Latn | vowel quality (by rule) | 1 | rules with tone | number words |
| Ivatan | `ivv` | Latn | stress (by rule), schwa | 3 | rules with stress | a word list with ə |
| Iwaidja | `ibd` | Latn | spelling not fixed | 1 | rules | a present-day spelling guide |
| Iwal | `kbm` | Latn | stress | 3 | rules | a word list with stress |
| Ixcatlán Mazatec | `mzi` | Latn | tone | 3 | rules with tone | a word list with tone |
| Ixil | `ixl` | Latn | stress (by rule) | 2 | rules with stress | rules of the other two towns |
| Izii | `izz` | Latn | tone (in part), vowel quality (in part) | 2 | rules with tone | a table of the letters |
| Izon | `ijc` | Latn | tone | 2 | rules with tone | a word list with tone |
| Iñupiaq | `ipk` | Latn | consonant quality (by rule) | 1 | rules | a source for the stress |
| Jalapa Mazatec | `maj` | Latn | tone | 3 | rules with tone | a word list with tone |
| Jamaican Creole | `jam` | Latn | stress (in part), spelling not fixed | 2 | rules with stress | text in English spelling |
| Jamamadí | `jaa` | Latn | nasality, consonant quality (by rule), stress | 3 | rules | a word list with nasal vowels |
| Jambi Malay | `jax` | Latn | schwa, stress (by rule) | 3 | rules with stress | which e is ə |
| Jamiltepec Mixtec | `mxt` | Latn | tone | 3 | rules with tone | a word list with tone |
| Jarai | `jra` | Latn | glottal stop (by rule), vowel length (by rule) | 1 | rules with stress | a word list to measure it |
| Javanese | `jv` | Latn | schwa, vowel quality (by rule), stress (by rule) | 3 | rules with stress; word list | words with e outside the list |
| Jejueo | `jje` | Hang | consonant quality (by rule), long consonants (in part) | 1 | rules | tense consonants at the seam of compounds |
| Jenaama Bozo | `bze` | Latn | tone | 3 | rules | a word list with tone |
| Jibu | `jib` | Latn | vowel quality, tone | 3 | rules with tone | a word list with vowel quality and tone |
| Jiiddu | `jii` | Latn | vowel quality, stress (not described) | 3 | rules | any second source for letters |
| Jingpho | `kac` | Latn | tone, glottal stop | 3 | rules with tone | a word list with tone and the glottal stop |
| Jju | `kaj` | Latn | tone | 3 | rules with tone | a word list with tone |
| Jola-Fonyi | `dyo` | Latn | nothing | 2 | rules | a source for the stress |
| Juba Arabic | `pga` | Latn | stress (by rule) | 2 | rules with stress | 21 to 99 and joined hundreds in a source for the language itself |
| Jur Modo | `bex` | Latn | tone | 3 | rules | a word list with tone |
| Juǀʼhoan | `ktz` | Latn | tone, nasality | 3 | rules | a word list with tone and nasal vowels |
| Jèrriais | `nrf` | Latn | stress (by rule), silent letters (by rule) | 1 | rules with stress | which h is sounded |
| K'iche' | `quc` | Latn | vowel length, stress (by rule) | 3 | rules with stress | a word list with length |
| Kabardian | `kbd` | Cyrl | stress (in part), vowel quality | 3 | rules with stress | a list of endings outside the stem |
| Kabiyè | `kbp` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Kabyle | `kab` | Latn | consonant quality (by rule), unwritten vowels (by rule) | 2 | rules with stress | emphatic r |
| Kadazandusun | `dtp` | Latn | stress (not described), glottal stop (in part), consonant quality (by rule) | 2 | rules | a source for the stress |
| Kadiwéu | `kbc` | Latn | stress, consonant quality (by rule) | 3 | rules | a word list with stress |
| Kagayanen | `cgc` | Latn | stress (not described), consonant quality (by rule), glottal stop | 3 | rules with stress | a source for the stress |
| Kaingang | `kgp` | Latn | consonant quality (by rule) | 1 | rules with stress | dialect choice for the nasals |
| Kaitag | `xdq` | Cyrl | stress (by rule) | 2 | rules with stress | number words |
| Kakabai | `kqf` | Latn | stress (by rule) | 1 | rules with stress | a word list with stress |
| Kakataibo | `cbr` | Latn | stress | 3 | rules with stress | a word list with stress |
| Kako | `kkj` | Latn | tone | 3 | rules with tone | a word list with tone |
| Kala Lagaw Ya | `mwp` | Latn | vowel length, stress | 3 | rules | a word list with vowel length and stress |
| Kalaallisut | `kl` | Latn | vowel quality (by rule), consonant quality (by rule) | 1 | rules | number words above 12 |
| Kalabari | `ijn` | Latn | tone, nasality (in part) | 3 | rules | a word list with tone; number words |
| Kalagan | `kqe` | Latn | glottal stop, vowel length (in part), stress | 3 | rules with stress | a list of words that end in a glottal stop |
| Kalam | `kmh` | Latn | stress | 3 | rules | a word list with stress |
| Kalanga | `kck` | Latn | tone (in part), consonant quality | 3 | rules with tone | a word list with the breathy stops |
| Kalenjin | `kln` | Latn | tone, vowel quality, vowel length (in part) | 3 | rules | a word list with tone and vowel quality |
| Kali'na | `car` | Latn | vowel length (by rule), glottal stop (by rule) | 1 | rules with stress | one spelling norm for the four dialects |
| Kalmyk | `xal` | Cyrl | unwritten vowels | 3 | rules with stress | a source for ə between consonants |
| Kaluli | `bco` | Latn | nasality | 3 | rules | a word list with nasal vowels |
| Kamano | `kbq` | Latn | stress (not described) | 2 | rules | number words |
| Kamba | `kam` | Latn | tone, vowel length (in part) | 3 | rules | a source that sets letters against sounds |
| Kambaata | `ktb` | Latn | pitch accent | 3 | rules | a word for zero; a word list with the accent |
| Kanasi | `soq` | Latn | glottal stop, stress | 3 | rules | a word list with the glottal stop |
| Kanembu | `kbl` | Latn | tone, vowel quality | 3 | rules | a word list with tone |
| Kaninuwa | `wat` | Latn | stress (not described), consonant quality (by rule) | 2 | rules | a source for the stress; the value of v |
| Kankanaey | `kne` | Latn | stress, glottal stop, schwa (in part) | 3 | rules with stress | a word list with stress and the glottal stop |
| Kanuri | `knc` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Kaonde | `kqn` | Latn | tone | 3 | rules | a word list with tone |
| Kapampangan | `pam` | Latn | stress (in part), glottal stop | 3 | rules with stress; word list | a word list with the glottal stop |
| Kapanawa | `kaq` | Latn | nasality, stress (not described) | 3 | rules | a word list with nasal vowels |
| Kapingamarangi | `kpg` | Latn | consonant quality (by rule) | 1 | rules | a source for the stress |
| Kaqchikel | `cak` | Latn | stress (by rule), vowel quality (in part) | 1 | rules with stress | native numbers 220 to 799 |
| Kara (Papua New Guinea) | `leu` | Latn | tone (in part) | 2 | rules with stress | a word list with stress |
| Karachay-Balkar | `krc` | Cyrl | stress (in part) | 2 | rules with stress | endings that look like other endings (-ды, -ма, -са after a vowel) |
| Karajá | `kpj` | Latn | vowel quality, stress | 3 | rules | a word list with vowel quality |
| Karakalpak | `kaa` | Latn | stress (by rule) | 2 | rules with stress |  |
| Karakalpak (Cyrillic) | `kaa-cyrl` | Cyrl | stress (by rule) | 2 | rules with stress |  |
| Karamojong | `kdj` | Latn | tone, vowel quality (in part) | 3 | rules | a word list with tone |
| Karekare | `kai` | Latn | tone, vowel length, schwa (by rule) | 3 | rules with tone | a word list with tone and vowel length |
| Karelian | `krl` | Latn | consonant quality (in part) | 1 | rules with stress | a word list with soft and hard consonants before e |
| Karkar-Yuri | `yuj` | Latn | glottal stop, consonant quality, stress (not described) | 3 | rules | a word list with the glottal stop |
| Karo Batak | `btx` | Latn | e and ɯ in plain spelling, stress | 2 | rules | a list of numbers above ten; a source on stress |
| Kasem | `xsm` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Kashubian | `csb` | Latn | stress | 3 | rules with stress | a word list with stress |
| Kasua | `khs` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Kayabí | `kyz` | Latn | vowel quality | 3 | rules with stress | a word list with vowel quality |
| Kayah | `kyu` | Kali | tone (in part) | 1 | rules with tone | running text in Kayah Li |
| Kayapó | `txu` | Latn | nasality, unwritten vowels (by rule) | 3 | rules with stress | a word list with nasal vowels |
| Kazakh | `kk` | Cyrl | vowel quality (by rule), stress (by rule) | 2 | rules with stress | the glides under и and у |
| Kazakh (Arabic) | `kk-arab` | Arab | vowel quality, stress (by rule) | 3 | rules into the spelling of `kk` | a word list with vowel quality |
| Kazakh (Latin) | `kk-latn` | Latn | vowel quality, spelling not fixed | 3 | rules into the spelling of `kk` | alphabet chosen for the whole text |
| Kaʼapor | `urb` | Latn | nasality (in part), spelling not fixed | 1 | rules with stress | a word list to measure it |
| Keapara | `khz` | Latn | consonant quality (in part) | 1 | rules | number words above 100 |
| Kenga | `kyq` | Latn | tone | 3 | rules | a word list with tone |
| Kenyang | `ken` | Latn | tone (by rule), vowel quality (by rule) | 1 | rules with tone | a longer text to check |
| Kerinci | `kvr` | Latn | vowel quality | 3 | rules with stress | a word list with vowel quality |
| Khakas | `kjh` | Cyrl | stress (by rule) | 1 | rules with stress | a source for the stress |
| Khalaj ¹ | `klj` | Latn | stress (by rule) | 1 | rules with stress | three lengths in the long vowels |
| Khanty | `kca` | Cyrl | vowel length | 3 | rules with stress | a mark that tells Shuryshkar from Kazym texts |
| Khasi | `kha` | Latn | vowel length | 3 | rules with stress | a word list with vowel length |
| Khiamniungan Naga | `kix` | Latn | tone (in part) | 1 | rules with tone | the primer has other number words and no tones |
| Khoekhoe | `naq` | Latn | tone, consonant quality (by rule) | 3 | rules with stress | a word list with tone |
| Khumi | `cnk` | Latn | tone | 3 | rules | a word list with tone |
| Kikuyu | `ki` | Latn | tone, vowel length | 3 | rules | a word list with tone and length |
| Kildin Sámi | `sjd` | Cyrl | vowel length (in part), consonant quality (in part) | 1 | rules with stress |  |
| Kilivila | `kij` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Kimbundu | `kmb` | Latn | tone | 3 | rules | a word list with tone; nasal harmony |
| Kinaray-a | `krj` | Latn | stress (in part), glottal stop | 3 | rules with stress | a word list with the glottal stop |
| Kinyarwanda | `rw` | Latn | tone, vowel length | 3 | rules | a word list with tone and length |
| Kirike | `okr` | Latn | tone, nasality | 3 | rules | a text; a word list with tone |
| Kisar | `kje` | Latn | consonant quality (by rule), glottal stop, stress | 3 | rules | a word list with the glottal stop and stress |
| Kituba | `ktu` | Latn | tone, vowel length | 3 | rules | a word list with tone and vowel length |
| Klingon | `tlh` | Latn | stress | 3 | rules with stress | the part of speech, which moves the stress |
| Kobon | `kpw` | Latn | stress | 3 | rules | a word list with stress |
| Kogi | `kog` | Latn | vowel quality | 3 | rules with stress | a word list with vowel quality |
| Koine Greek (1st century) | `grc-koine` | Grek | nothing | 1 | rules with stress | a word for 0 |
| Koine Greek (4th century) | `grc-koine4` | Grek | nothing | 1 | rules with stress | a word for 0 |
| Kokborok | `trp` | Latn | nothing | 1 | rules with tone | a letter table; the Bengali script |
| Kom | `bkm` | Latn | tone (in part) | 1 | rules with tone | a word list that tells high from mid |
| Komba | `kpf` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Komering | `kge` | Latn | glottal stop | 3 | rules with stress | a list of words that keep the last k |
| Komi-Permyak | `koi` | Cyrl | stress, vowel quality | 3 | rules with stress | a word list with stress and vowel quality |
| Komi-Zyrian | `kv` | Cyrl | nothing | 1 | rules with stress |  |
| Konai | `kxw` | Latn | stress (not described), tone | 3 | rules | a word list with tone |
| Kongo | `kon` | Latn | tone, vowel length | 3 | rules | a word list with tone and vowel length |
| Konkomba | `xon` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Konni | `kma` | Latn | tone, vowel quality (by rule), nasality (by rule) | 3 | rules with tone | a word list with tone |
| Konso | `kxc` | Latn | nothing | 1 | rules | a word list |
| Konzo | `koo` | Latn | tone, vowel quality | 3 | rules | a source for ï ü |
| Koorete | `kqy` | Latn | tone | 3 | rules | the published alphabet guide |
| Korafe | `kpr` | Latn | stress (by rule) | 2 | rules with stress | number words |
| Korean | `ko` | Hang | consonant quality (by rule) | 2 | rules and word lists | tense consonants at the seam of compounds |
| Koreguaje | `coe` | Latn | tone, nasality (in part) | 3 | rules | a word list with tone |
| Koromfe | `kfz` | Latn | vowel quality, stress (not described) | 1 | rules | a word list with ʌ |
| Koronadal Blaan | `bpr` | Latn | stress (in part) | 2 | rules with stress | a list of suffixes |
| Koryak | `kpy` | Cyrl | stress (by rule) | 2 | rules with stress | a source for the stress |
| Kosraean | `kos` | Latn | vowel length, stress (not described) | 3 | rules | a word list with vowel length |
| Kotafon Gbe | `kqk` | Latn | tone | 3 | rules with tone | a word list with tone |
| Kotava | `avk` | Latn | nothing | 2 | rules with stress |  |
| Koti | `eko` | Latn | tone | 3 | rules | a word list with tone |
| Kouya | `kyf` | Latn | tone | 3 | rules with tone | a description of the alphabet of Kouya itself |
| Koyra Chiini | `khq` | Latn | nothing | 1 | rules | word between hundreds and the rest |
| Koyraboro Senni | `ses` | Latn | consonant quality (by rule) | 1 | rules | a word list to measure it |
| Krio | `kri` | Latn | tone | 3 | rules with tone | a word list with tone |
| Kriol | `rop` | Latn | spelling not fixed (in part) | 0 | rules | a word list to measure it |
| Kuanua (Tolai) | `ksd` | Latn | stress (by rule), vowel quality (by rule) | 2 | rules with stress | where o is ɔ |
| Kuanyama | `kua` | Latn | tone | 3 | rules | letter table with sounds |
| Kubu | `kvb` | Latn | schwa, stress (not described) | 3 | rules | which e is ə |
| Kukatja | `kux` | Latn | nothing | 1 | rules with stress | a word list to measure it |
| Kuku | `ukv` | Latn | tone, vowel quality (in part) | 3 | rules | a word list with tone |
| Kuku-Yalanji | `gvn` | Latn | stress | 3 | rules | a word list with stress |
| Kuman | `kue` | Latn | tone, stress (not described) | 3 | rules | a word list with tone |
| Kumyk | `kum` | Cyrl | stress (in part) | 2 | rules with stress | words of two syllables in -ман and -сан; -быз and -сыз after a vowel |
| Kunbarlang | `wlg` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Kuni-Boazi | `kvg` | Latn | stress (not described) | 2 | rules | the meaning of the accents |
| Kunimaipa | `kup` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Kunjen | `kjn` | Latn | stress | 3 | rules | a word list with stress |
| Kuo | `xuo` | Latn | tone (in part) | 1 | rules with tone | a word list to measure it |
| Kupang Malay | `mkn` | Latn | stress (in part), vowel quality (in part), glottal stop, schwa | 3 | rules with stress | a word list with the glottal stop and ə |
| Kupsabiny | `kpz` | Latn | vowel quality (by rule), tone | 3 | rules | a word list with tone |
| Kurdish (Kurmanji) | `ku` | Latn | stress (by rule), consonant quality | 3 | rules with stress | aspirated against plain stops |
| Kurdish (Kurmanji, Cyrillic) | `ku-cyrl` | Cyrl | stress (by rule) | 2 | rules into the spelling of `ku` | as the Latin file |
| Kurdish (Sorani) | `ckb` | Arab | unwritten vowels (by rule), stress (by rule) | 2 | rules with stress |  |
| Kuria | `kuj` | Latn | tone, vowel quality (in part) | 3 | rules | a word list with tone |
| Kusaal | `kus` | Latn | tone, vowel quality, nasality, consonant quality (by rule) | 3 | rules with tone | a word list with tone, vowel quality and nasal vowels |
| Kuuk Thaayorre | `thd` | Latn | stress | 3 | rules | a word list with stress |
| Kven | `fkv` | Latn | nothing | 1 | rules with stress |  |
| Kwaio | `kwd` | Latn | consonant quality (by rule) | 1 | rules with stress | a word list to measure it |
| Kwak'wala | `kwk` | Latn | stress (by rule) | 2 | rules with stress | the number words for each class of things |
| Kwamera | `tnk` | Latn | stress (in part), consonant quality (by rule), vowel quality (by rule) | 2 | rules with stress | a word list with stress |
| Kwara'ae | `kwf` | Latn | stress, vowel quality | 3 | rules | a word list with vowel quality |
| Kwoma | `kmo` | Latn | glottal stop | 3 | rules with stress | a word list with the glottal stop |
| Kyaka | `kyc` | Latn | tone | 3 | rules with stress | a word list with tone |
| Kyrgyz | `ky` | Cyrl | consonant quality (by rule), stress (by rule) | 2 | rules with stress |  |
| Kyrgyz (Arabic) | `ky-arab` | Arab | vowel quality | 3 | rules into the spelling of `ky` |  |
| Kâte | `kmg` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Kölsch | `ksh` | Latn | pitch accent, vowel quality | 3 | rules with stress | a word list with accent and vowel quality |
| Lacandon | `lac` | Latn | vowel length, tone, stress | 3 | rules | a word list with vowel length and tone |
| Lacid | `lsi` | Latn | tone | 3 | rules with tone | a word list with tone |
| Ladin | `lld` | Latn | stress (in part), vowel quality | 3 | rules with stress | a word list with vowel quality |
| Ladino | `lad` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Lahu | `lhu` | Latn | nothing | 1 | rules with tone | a word list to measure it |
| Lak | `lbe` | Cyrl | stress (in part) | 2 | rules with stress | a word list with stress |
| Lakota | `lkt` | Latn | stress (in part) | 2 | rules with stress | a word for a million |
| Lala | `nrz` | Latn | vowel length (by rule) | 1 | rules with stress | words without clear stress |
| Lala-Bisa | `leb` | Latn | tone, vowel length | 3 | rules | a present-day description |
| Lama | `las` | Latn | tone | 3 | rules with tone | a word list with tone |
| Lambayeque Quechua | `quf` | Latn | vowel quality, consonant quality (by rule) | 3 | rules | a word list with vowel quality |
| Lamboya | `lmy` | Latn | vowel length (by rule) | 2 | rules with stress | a list of prefixed stems |
| Lamnso' | `lns` | Latn | tone | 3 | rules with tone | a word list with tone |
| Lampung Api | `ljp` | Latn | schwa (in part), stress (by rule) | 1 | rules with stress | which final k is said as k |
| Lampung Nyo | `abl` | Latn | stress (by rule) | 1 | rules with stress | which final k is said as k |
| Lango | `laj` | Latn | tone, vowel quality (in part) | 3 | rules | a word list with tone |
| Latgalian | `ltg` | Latn | pitch accent, vowel quality | 3 | rules with stress | a word list with accent and vowel quality |
| Latin | `la` | Latn | vowel length, stress (by rule) | 3 | rules with stress and word list | vowel length of words without macrons outside the list |
| Latvian | `lv` | Latn | vowel quality, pitch accent, stress (by rule) | 3 | rules with stress | open and close e o by word; the tones |
| Lau | `llu` | Latn | stress, consonant quality (by rule) | 3 | rules | a word list with stress |
| Lawangan | `lbx` | Latn | schwa (in part), stress (not described) | 2 | rules | a source for the stress |
| Laz | `lzz` | Geor | stress (in part) | 2 | rules with stress | a word list with stress |
| Lealao Chinantec | `cle` | Latn | stress (not described) | 2 | rules with tone | a source for the stress |
| Ledo Kaili | `lew` | Latn | glottal stop (in part), vowel quality | 2 | rules with stress | a word list; a word for zero |
| Lendu | `led` | Latn | tone (in part) | 2 | rules with tone | a word list with tone |
| Lewo | `lww` | Latn | consonant quality (by rule), vowel quality (by rule), stress (by rule) | 2 | rules with stress | a word list to measure it |
| Lezgian | `lez` | Cyrl | consonant quality, stress (not described) | 3 | rules with stress | a dictionary that marks the plain stops |
| Liberia Kpelle | `kpe` | Latn | tone (in part) | 1 | rules with tone | running text |
| Libido | `liq` | Latn | pitch accent | 3 | rules | a word for zero; a word list with the accent |
| Ligurian | `lij` | Latn | vowel length (in part), stress (by rule) | 2 | rules with stress | long vowels that are not marked |
| Liko | `lik` | Latn | tone | 3 | rules with tone | a word list with tone |
| Lillooet | `lil` | Latn | stress (not described) | 2 | rules with stress | the vowel changes as rules |
| Limbum | `lmp` | Latn | tone | 3 | rules with tone | a word list with tone |
| Limburgish | `li` | Latn | pitch accent, spelling not fixed (in part) | 3 | rules with stress | a word list with accent |
| Lingala | `ln` | Latn | tone, vowel quality (in part) | 3 | rules with tone | a word list with tone; texts without ɛ ɔ |
| Lingua Franca Nova | `lfn` | Latn | stress (by rule) | 2 | rules with stress |  |
| Lisu | `lis` | Lisu | nothing | 1 | rules with tone | a word list to measure it |
| Lithuanian | `lt` | Latn | stress, vowel length (in part), pitch accent | 3 | stress lexicon and stress model | the two accents |
| Livonian | `liv` | Latn | pitch accent | 3 | rules with stress | a word list with accent |
| Livvi | `olo` | Latn | consonant quality (by rule) | 2 | rules with stress |  |
| Lobi | `lob` | Latn | tone (in part), nasality, consonant quality (by rule) | 3 | rules with tone | a word list with nasal vowels |
| Logooli | `rag` | Latn | vowel quality (in part), vowel length (in part), tone | 3 | rules | a word list with tone |
| Lojban | `jbo` | Latn | nothing | 2 | rules with stress |  |
| Loko | `lok` | Latn | tone | 3 | rules | a word list with tone |
| Lole | `llg` | Latn | consonant quality (by rule), glottal stop (by rule) | 1 | rules with stress | a word list to measure it |
| Lombard | `lmo` | Latn | vowel quality | 3 | rules with stress | a word list with vowel quality |
| Lomwe | `ngl` | Latn | tone | 3 | rules | running text |
| Louisiana Creole | `lou` | Latn | spelling not fixed (in part) | 1 | rules with stress | a source for the stress |
| Low German | `nds` | Latn | vowel length (in part), vowel quality (in part), stress (by rule) | 2 | rules with stress | a file for each dialect group |
| Lower Sorbian | `dsb` | Latn | stress (in part), vowel quality | 3 | rules with stress | a word list with vowel quality |
| Lowland Tarahumara | `tac` | Latn | unwritten vowels (by rule) | 2 | rules with stress | a list of words with stress |
| Lozi | `loz` | Latn | tone | 3 | rules | a word list with tone |
| Luba-Katanga | `lub` | Latn | tone | 3 | rules with tone | a word list with tone |
| Luba-Lulua | `lua` | Latn | tone, vowel length (in part) | 3 | rules with tone | a word list with tone |
| Luchazi | `lch` | Latn | tone, vowel length (in part) | 3 | rules | a word list with accent and tone |
| Luganda | `lg` | Latn | tone, vowel length (by rule) | 3 | rules | a word list with tone |
| Lugbara | `lgg` | Latn | tone, vowel quality (in part) | 3 | rules with tone | a word list with tone |
| Lukpa | `dop` | Latn | tone | 3 | rules with tone | a word list with tone |
| Lule Sámi | `smj` | Latn | long consonants, spelling not fixed (in part) | 3 | rules with stress | a word list with long consonants |
| Lumun | `lmd` | Latn | tone, schwa | 3 | rules | a word list with tone and ə |
| Lunda | `lun` | Latn | tone | 3 | rules with tone | a word list with tone |
| Luo | `luo` | Latn | tone, vowel quality | 3 | rules | a word list with tone and vowel set |
| Lushootseed | `lut` | Latn | nothing | 2 | rules with stress |  |
| Luvale | `lue` | Latn | tone, vowel length | 3 | rules | a word list with tone and vowel length |
| Luxembourgish | `lb` | Latn | vowel quality (in part), stress (in part), word seams | 3 | lexicon and letter model | the final n that drops before most consonants |
| Luyana | `lyn` | Latn | tone | 3 | rules with stress | a word list with tone |
| Luyia | `luy` | Latn | tone, consonant quality (in part) | 3 | rules | a letter table for each variety |
| Lycian | `xlc` | Latn, Lyci | stress (not described), vowel quality | 3 | rules | a word list with vowel quality |
| Lydian | `xld` | Latn, Lydi | vowel length, vowel quality | 3 | rules with stress | a word list with vowel length and vowel quality |
| Ma'di | `mhi` | Latn | middle tone | 2 | rules with tone | a source for the spelling in Uganda |
| Maasai | `mas` | Latn | tone, vowel quality (in part) | 3 | rules with tone | a word list with tone |
| Maasina Fulfulde | `ffm` | Latn | nothing | 1 | rules | regional tens |
| Maay | `ymm` | Latn | stress (not described) | 2 | rules | value of gh and q by region |
| Macedonian | `mk` | Cyrl | stress (by rule) | 2 | rules with stress and word list | loans with odd stress |
| Machiguenga | `mcb` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Macuxi | `mbc` | Latn | tone, vowel quality | 3 | rules with stress | a word list with tone and vowel quality |
| Madak | `mmx` | Latn | glottal stop | 3 | rules with stress | a list of words that end in a glottal stop |
| Madurese | `mad` | Latn | vowel quality (by rule), stress (by rule) | 1 | rules with stress | a source for the stress |
| Mafa | `maf` | Latn | tone (in part), consonant quality (by rule) | 1 | rules with tone | tones for text without marks |
| Mag-Indi Ayta | `blx` | Latn | stress, glottal stop, schwa | 3 | rules with stress | a list of words that end in a glottal stop |
| Magdalena Peñasco Mixtec | `xtm` | Latn | tone, nasality (by rule) | 3 | rules with tone | a word list with tone |
| Maguindanaon | `mdh` | Latn | schwa | 3 | rules with stress | spelling guide |
| Makaa | `mcp` | Latn | tone (in part) | 1 | rules with tone | a word list with tone |
| Makasae | `mkz` | Latn | vowel quality (in part) | 2 | rules | a word list |
| Makassarese | `mak` | Latn | stress (in part) | 2 | rules with stress | a word list with the short endings that do not count for the stress |
| Makhuwa | `vmw` | Latn | tone (by rule) | 1 | rules | tone rules by verb form |
| Makhuwa-Meetto | `mgh` | Latn | tone | 3 | rules | letter table for Meetto itself |
| Makonde | `kde` | Latn | tone | 3 | rules with stress and tone | a word list with tone |
| Maká | `mca` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Malagasy | `mg` | Latn | stress (in part) | 2 | rules with stress | words in -na without the weak ending |
| Malay | `ms` | Latn | schwa, stress (by rule) | 3 | rules with stress and word list | e or ə where Malay differs from Indonesian |
| Malba Birifor | `bfo` | Latn | tone | 3 | rules with tone | a source for tone |
| Malila | `mgq` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Maliseet-Passamaquoddy | `pqm` | Latn | pitch accent | 3 | rules | a word list with accent |
| Maltese | `mt` | Latn | vowel length (by rule), stress (by rule), vowel quality | 3 | rules with stress | a word list with length |
| Mam | `mam` | Latn | stress (by rule), vowel length | 3 | rules with stress | a word list with vowel length |
| Mamanwa | `mmn` | Latn | stress (in part), glottal stop | 3 | rules with stress | a list of words that end in a glottal stop |
| Mamara Senoufo | `myk` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Mamasa | `mqj` | Latn | glottal stop, stress (in part) | 3 | rules with stress | a word list with the glottal stop |
| Mambila | `mzk` | Latn | tone | 3 | rules with tone | a word list with tone |
| Manam | `mva` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Manambu | `mle` | Latn | stress (not described), vowel length | 3 | rules | a phonology of the present spelling |
| Manchu | `mnc` | Mong | stress (not described) | 2 | rules |  |
| Mandar | `mdr` | Latn | stress (by rule) | 1 | rules with stress |  |
| Mandinka | `mnk` | Latn | tone | 3 | rules | a word list with tone |
| Mandjak | `mfv` | Latn | stress (not described), vowel quality | 3 | rules | the value of á against a |
| Manga Kanuri | `kby` | Latn | tone, consonant quality (by rule), vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Mangbetu | `mdj` | Latn | tone (low) | 2 | rules with tone | a word list with tone |
| Mangga Buang | `mmo` | Latn | stress (not described) | 2 | rules | number words |
| Mango | `mge` | Latn | tone, nasality (in part) | 3 | rules | a word list with tone |
| Mangseng | `mbh` | Latn | vowel quality | 3 | rules with stress | a word list with vowel quality |
| Mankanya | `knf` | Latn | stress (by rule) | 2 | rules | a list of prefixes |
| Mano | `mev` | Latn | tone (in part), consonant quality (in part) | 1 | rules with tone | a word list to measure it |
| Mansaka | `msk` | Latn | glottal stop, short vowels, stress | 3 | rules with stress | a word list with the glottal stop and the short vowels |
| Manx | `glv` | Latn | vowel length, vowel quality, consonant quality | 3 | rules with stress | a word list with vowel length and vowel quality |
| Manyika | `mxc` | Latn | tone (in part) | 1 | rules with stress | number words of Manyika |
| Maore Comorian | `swb` | Latn | stress (in part), consonant quality (in part) | 2 | rules with stress | a word list with stress |
| Mapos Buang | `bzh` | Latn | schwa | 3 | rules | a word list with ə |
| Mapudungun | `arn` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Mara | `mrh` | Latn | tone (in part) | 1 | rules with tone | value of y, tones |
| Marba | `mpg` | Latn | tone | 3 | rules with tone | a word list with tone |
| Margos-Yarowilca-Lauricocha Quechua | `qvm` | Latn | stress (by rule), vowel length (in part) | 2 | rules with stress | a word for a million |
| Marshallese | `mah` | Latn | vowel length, vowel quality (by rule), unwritten vowels (by rule) | 3 | rules | a word list with length and vowel height |
| Martu Wangka | `mpj` | Latn | nothing | 1 | rules with stress | a word list to measure it |
| Masaba | `myx` | Latn | tone, vowel length (in part) | 3 | rules | a word list with tone |
| Masalit | `mls` | Latn | tone | 3 | rules | a word list with tone |
| Masbatenyo | `msb` | Latn | stress (in part), glottal stop | 3 | rules with stress | a word list with the glottal stop |
| Maskelynes | `klv` | Latn | consonant quality (by rule), stress | 3 | rules | a word list with stress |
| Matal | `mfh` | Latn | tone | 3 | rules with tone | a description of the alphabet of Matal itself |
| Matengo | `mgv` | Latn | vowel quality, tone, vowel length | 3 | rules | a word list with vowel quality, tone and vowel length |
| Matigsalug Manobo | `mbt` | Latn | glottal stop | 3 | rules with stress | a list of words that end in a glottal stop |
| Matsés | `mcf` | Latn | stress, consonant quality (by rule) | 3 | rules with stress | a word list with stress |
| Mauritian Creole | `mfe` | Latn | consonant quality (by rule) | 1 | rules with stress | a decision on ʦ ʣ before i |
| Mauwake | `mhl` | Latn | stress (by rule) | 2 | rules with stress | a text of the language |
| Mawng | `mph` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Maxakalí | `mbl` | Latn | stress, vowel quality | 3 | rules | a word list with vowel quality |
| Maybrat | `ayz` | Latn | schwa (by rule), stress (in part) | 2 | rules with stress | a word list with stress |
| Mayo | `mfy` | Latn | stress (in part), consonant quality (by rule) | 2 | rules with stress | a word list to measure it |
| Mbembe (Cross River) | `mfn` | Latn | tone, open vowels outside the root | 3 | rules | a word list with tone |
| Mbuko | `mqb` | Latn | tone (in part) | 1 | rules with tone | whether c j are t͡s d͡z |
| Mbula | `mna` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Mbunda | `mck` | Latn | tone | 3 | rules | a word list with tone |
| Me'phaa of Malinaltepec | `tcf` | Latn | tone | 3 | rules with tone | a word list; number words in this spelling |
| Meadow Mari | `mhr` | Cyrl | stress (in part) | 2 | rules with stress | a list of stress exceptions |
| Medumba | `byv` | Latn | tone (in part), vowel quality | 3 | rules with tone | a word list with vowel quality |
| Mekeo | `mek` | Latn | glottal stop (in part), stress (in part) | 2 | rules with stress | a word list with stress and the glottal stops |
| Melpa | `med` | Latn | vowel quality, consonant quality | 3 | rules | a word list with ɪ ʊ and the dentals; number words |
| Mende | `men` | Latn | tone (in part), nasality, consonant quality (by rule) | 3 | rules with tone | a word list with nasal vowels |
| Mentawai | `mwv` | Latn | stress (by rule) | 1 | rules with stress | which final k is said as k; number words |
| Menya | `mcr` | Latn | tone, stress | 3 | rules | a word list with tone |
| Merey | `meq` | Latn | tone | 3 | rules with tone | a word list with tone |
| Meriam Mir | `ulk` | Latn | stress (not described), vowel length | 3 | rules with stress | a spelling guide |
| Meru | `mer` | Latn | tone | 3 | rules | a word list with tone |
| Metaʼ | `mgo` | Latn | tone (in part) | 1 | rules with tone | a longer text to check |
| Metlatónoc Mixtec | `mxv` | Latn | tone, nasality (by rule) | 3 | rules with tone | a word list with tone |
| Mezquital Otomi | `ote` | Latn | tone, nasality | 3 | rules with stress and tone | a word list with tone and nasal vowels |
| Meänkieli | `fit` | Latn | nothing | 1 | rules with stress |  |
| Mi'kmaq | `mic` | Latn | schwa (by rule) | 1 | rules | a source for the stress |
| Miahuatlán Zapotec | `zam` | Latn | tone, consonant quality (in part), vowel length | 3 | rules with tone | a word list with tone and vowel length |
| Mian | `mpt` | Latn | tone | 3 | rules | a word list with tone |
| Michoacán Nahuatl | `ncl` | Latn | glottal stop | 3 | rules with stress | a word list with the glottal stop |
| Middle Dutch | `dum` | Latn | vowel length, schwa | 3 | rules with stress | a dated and placed standard |
| Middle English | `enm` | Latn | vowel length, vowel quality, consonant quality (by rule) | 3 | rules with stress | a word list with vowel length and vowel quality |
| Middle High German | `gmh` | Latn | vowel length (in part), vowel quality | 3 | rules with stress | a word list with vowel quality |
| Middle Irish | `mga` | Latn | consonant quality | 3 | rules with stress | a list of frequent forms |
| Middle Korean | `okm` | Hang | tone (in part), consonant quality (by rule) | 1 | rules | a list with tones for text without dots |
| Middle Low German | `gml` | Latn | vowel length | 3 | rules with stress | a word list with vowel length |
| Middle Persian | `pal` | Latn | stress (by rule) | 1 | rules with stress | number words |
| Middle Welsh | `wlm` | Latn | consonant quality (by rule), spelling not fixed | 2 | rules with stress | a word list by manuscript spelling |
| Migabac | `mpp` | Latn | stress (not described), vowel length | 3 | rules | a word list with vowel length |
| Min Dong | `cdo` | Latn | tone (by rule), consonant quality (by rule) | 1 | rules with tone | in Chinese characters: the native words that no list has, literary or colloquial reading |
| Min Nan | `nan` | Latn | tone (by rule) | 2 | rules with tone | Chinese characters are not read; where tone groups end |
| Minangkabau | `min` | Latn | stress (by rule) | 1 | rules with stress |  |
| Mingrelian | `xmf` | Geor | stress (by rule) | 2 | rules with stress |  |
| Minica Huitoto ¹ | `hto` | Latn | not known | 1 | rules with stress | numerals above 20 |
| Mirandese | `mwl` | Latn | vowel quality, schwa | 3 | rules with stress | a word list with vowel quality and ə |
| Misima | `mpx` | Latn | nothing | 1 | rules | a word list to measure it |
| Miskito | `miq` | Latn | vowel length (in part) | 1 | rules with stress | a word list with length |
| Miyobe | `soy` | Latn | tone | 3 | rules with tone |  |
| Mizo | `lus` | Latn | tone, vowel length (in part) | 3 | rules | a word list with tone |
| Moba | `mfq` | Latn | tone, nasality | 3 | rules with tone | a word list with tone and nasal vowels |
| Mofu-Gudur | `mif` | Latn | tone | 3 | rules with tone | whether j is d͡z |
| Mohawk | `moh` | Latn | nothing | 2 | rules with stress and tone | numbers from 10,000 |
| Mokilese | `mkj` | Latn | vowel quality, stress (not described) | 3 | rules | a word list with e and ɛ |
| Mokole | `mkl` | Latn | tone | 3 | rules with tone | a word list with tone |
| Moksha | `mdf` | Cyrl | schwa | 3 | rules with stress | a word list with ə |
| Mongo | `lol` | Latn | tone (in part) | 1 | rules with tone |  |
| Mongolian | `mn` | Cyrl | vowel quality (by rule), unwritten vowels (by rule), stress (by rule) | 2 | rules with stress | reduced and lost vowels after the first syllable |
| Monguor | `mjg` | Latn | vowel quality (by rule) | 1 | rules | a word for zero; a text |
| Mono | `mnh` | Latn | tone | 3 | rules with tone | a word list with tone |
| Mooré | `mos` | Latn | tone, vowel quality (in part) | 3 | rules | a word list with tone |
| Mopan Maya | `mop` | Latn | stress (by rule) | 1 | rules with stress | the published phonology, which was not read |
| Mori Atas | `mzq` | Latn | glottal stop, stress (not described) | 3 | rules | a word list with the glottal stop; number words |
| Moro | `mor` | Latn | tone, consonant quality (by rule) | 3 | rules | a word list with tone |
| Moru | `mgd` | Latn | tone, vowel quality (in part) | 3 | rules | a word list with tone |
| Motu | `meu` | Latn | stress (by rule) | 2 | rules with stress | a word list with stress |
| Mountain Koiali | `kpx` | Latn | stress (not described) | 2 | rules | number words |
| Mru | `mro` | Mroo | tone | 3 | rules | a word list with tone |
| Muinane | `bmr` | Latn | tone | 3 | rules with tone | a word list with tone |
| Mukulu | `moz` | Latn | tone | 3 | rules | a word list with tone |
| Muna | `mnb` | Latn | stress (by rule) | 1 | rules with stress | the few words with another stress |
| Mundang | `mua` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Mundari | `unr` | Nagm | inherent vowel (in part) | 1 | rules | the Bengali, Odia and Latin spellings |
| Mundurukú | `myu` | Latn | tone, nasality | 3 | rules | a word list with tone and nasal vowels |
| Munukutuba | `mkw` | Latn | tone, stress (not described) | 3 | rules | a word list with tone |
| Muong | `mtq` | Latn | nothing | 1 | rules with tone | the tone marks of the newspaper spelling |
| Murle | `mur` | Latn | tone, consonant quality (by rule) | 3 | rules with stress | a word list with tone |
| Murrinh-Patha | `mwf` | Latn | stress, consonant quality (by rule) | 3 | rules | a word list with stress |
| Murui Huitoto | `huu` | Latn | stress (in part) | 2 | rules with stress | a list of the suffixes that move the stress |
| Muscogee | `mus` | Latn | vowel length, vowel quality, pitch accent | 3 | rules with stress | a word list with vowel length, vowel quality and accent |
| Mussau-Emira | `emi` | Latn | nothing | 1 | rules with stress | a word list to measure it |
| Muyang | `muy` | Latn | tone, vowel quality | 3 | rules with tone | a phonology |
| Muyuw | `myw` | Latn | stress, unwritten vowels (by rule) | 3 | rules | a word list with stress |
| Mwaghavul | `sur` | Latn | tone | 3 | rules with tone | a word list with tone |
| Mwali Comorian | `wlc` | Latn | nothing | 1 | rules with stress | a word list of Mohéli; number words |
| Mwan | `moa` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | value of = and of the signs after a word |
| Mwani | `wmw` | Latn | pitch accent | 3 | rules | a word list with accent |
| Ménik | `tnr` | Latn | tone (not described), stress (not described), consonant quality (by rule) | 2 | rules | a description of the central vowels |
| Mòcheno | `mhn` | Latn | stress (by rule) | 1 | rules with stress | number words |
| Māori | `mi` | Latn | vowel length (in part), stress (by rule) | 3 | rules with stress | words outside the list in texts without macrons |
| N'Ko | `nqo` | Nkoo | tone (in part) | 1 | rules with tone | a source for the tone of unmarked vowels |
| Na'vi | `art-x-navi` | Latn | stress | 3 | rules with stress | a word list with stress |
| Na-kara | `nck` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Naasioi | `nas` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Nabak | `naf` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Nagamese | `nag` | Latn | schwa, stress (not described) | 3 | rules | which words have ə |
| Nakanai | `nak` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Nalik | `nal` | Latn | nothing | 1 | rules | number words above 100; a source for vowel length |
| Nambikuara | `nab` | Latn | stress | 3 | rules with tone | a word list with stress |
| Namuyi | `nmy` | Latn | nasality, tone (in part) | 3 | rules with tone | a word list with nasal vowels |
| Nanai | `gld` | Cyrl | vowel length, stress | 3 | rules | a word list with vowel length |
| Nande | `nnb` | Latn | tone (in part), vowel quality (in part) | 3 | rules with tone | a word list with tone and hooks |
| Napo Kichwa | `qvo` | Latn | consonant quality (by rule) | 2 | rules with stress | a list of the endings with [g] |
| Naro | `nhr` | Latn | tone (in part) | 1 | rules with tone | a word list with tone |
| Nasa Yuwe | `pbb` | Latn | stress (by rule) | 1 | rules with stress | a source for the stress |
| Nateni | `ntm` | Latn | tone (in part) | 2 | rules with tone | a word list with tone |
| Natügu | `ntu` | Latn | consonant quality (by rule) | 1 | rules | a list of loanwords and names |
| Navajo | `nv` | Latn | nothing | 1 | rules with tone |  |
| Nawat (Pipil) | `ppl` | Latn | stress (by rule), consonant quality (by rule) | 2 | rules with stress | k voiced by town |
| Nawdm | `nmz` | Latn | tone | 3 | rules | the tones of the dictionary of 2013 |
| Naxi | `nxq` | Latn | nothing | 1 | rules with tone | a word list to measure it |
| Ndau | `ndc` | Latn | tone (in part) | 1 | rules with stress | number words |
| Ndjébbana | `djj` | Latn | stress (by rule) | 2 | rules with stress | a word list to measure it |
| Ndonga | `ndo` | Latn | tone, consonant quality (by rule) | 3 | rules | letter table with sounds |
| Ndzwani Comorian | `wni` | Latn | consonant quality (in part), vowel quality | 3 | rules with stress | Arabic-script texts |
| Neapolitan | `nap` | Latn | vowel quality, stress (in part), long consonants (by rule) | 3 | rules with stress | open and closed e o by word |
| Negeri Sembilan Malay | `zmi` | Latn | vowel quality | 3 | rules | a word list with vowel quality |
| Nehan | `nsn` | Latn | stress (in part), vowel quality | 3 | rules with stress | a word list with vowel quality |
| Nend | `anh` | Latn | stress (not described) | 2 | rules | number words |
| Ngaanyatjarra | `ntj` | Latn | nothing | 1 | rules with stress | a word list to measure it |
| Ngaju | `nij` | Latn | glottal stop, vowel quality, stress (by rule) | 3 | rules with stress | a decision on the final glottal stop |
| Nganasan | `nio` | Cyrl | consonant quality, stress (in part) | 3 | rules with stress | value of ҫ |
| Ngangam | `gng` | Latn | tone | 3 | rules with tone | a word list with tone |
| Ngas | `anc` | Latn | tone, vowel quality (in part) | 3 | rules with tone | a word list with tone |
| Ngazidja Comorian | `zdj` | Latn | consonant quality (in part) | 1 | rules with stress | Arabic-script texts |
| Ngiemboon | `nnh` | Latn | tone (in part), consonant quality (by rule) | 1 | rules with tone | a word list with tone |
| Ngizim | `ngi` | Latn | tone, vowel length | 3 | rules | a text; a word list |
| Ngäbere | `gym` | Latn | stress, consonant quality | 3 | rules with stress | a word list with stress |
| Nheengatu | `yrl` | Latn | nothing | 2 | rules with stress | older spellings |
| Nias | `nia` | Latn | consonant quality (in part), glottal stop (in part), stress (by rule) | 1 | rules with stress | a stress statement in a grammar |
| Nigerian Fulfulde | `fuv` | Latn, Arab | stress (not described) | 2 | rules | a source for the stress |
| Nigerian Pidgin | `pcm` | Latn | tone, spelling not fixed | 3 | rules with tone | a transcribed text to measure it |
| Nii | `nii` | Latn | consonant quality, stress | 3 | rules | a word list with stress |
| Niuean | `niu` | Latn | vowel length (in part) | 2 | rules with stress | a list of later loans with t |
| Nivaclé | `cag` | Latn | stress (by rule) | 1 | rules with stress | which small words lean on the next |
| Nivkh | `niv` | Cyrl | stress | 3 | rules with stress | a word list with stress |
| Nobiin | `fia` | Copt | tone, spelling not fixed | 3 | rules with tone | a word list with tone |
| Nobonob | `gaw` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Nogai | `nog` | Cyrl | stress (by rule), consonant quality (by rule) | 1 | rules with stress | a source for unstressed affixes |
| Nomatsiguenga | `not` | Latn | tone | 3 | rules with tone | a word list with tone |
| Nong Zhuang | `zhn` | Latn | nothing | 1 | rules with tone | a word list with tone values |
| Noon | `snf` | Latn | stress (not described), tone (not described) | 2 | rules | a source for the stress |
| Noone | `nhu` | Latn | tone | 3 | rules with tone | a word list with tone |
| Nopala Chatino | `cya` | Latn | tone | 3 | rules with stress | a word list with tone |
| North Bolivian Quechua | `qul` | Latn | stress (by rule) | 2 | rules with stress | a phonology of this dialect |
| North Frisian | `frr` | Latn | vowel quality (in part), stress (in part) | 2 | rules with stress | a word list of one dialect |
| North Frisian (Mooring) | `frr-mooring` | Latn | stress (in part), consonant quality (by rule) | 2 | rules with stress | a word list of this dialect |
| North Frisian (Sylt) | `frr-sylt` | Latn | stress (by rule), schwa | 3 | rules with stress | any printed description of the sounds |
| North Junín Quechua | `qvn` | Latn | stress (by rule), vowel length (in part) | 2 | rules with stress | number words in a text |
| North Tanna | `tnn` | Latn | vowel length, stress (by rule) | 3 | rules with stress | a word list with vowel length |
| Northeast Kiwai | `kiw` | Latn | tone, vowel length (in part) | 3 | rules | a word list with tone |
| Northern Conchucos Quechua | `qxn` | Latn | stress (by rule), vowel length (in part) | 2 | rules with stress | s said as h before vowels |
| Northern Dagara | `dgi` | Latn | tone | 2 | rules with tone | a word list with tone |
| Northern Kankanay | `xnn` | Latn | stress, glottal stop, schwa | 3 | rules with stress | a word list with stress, the glottal stop and ə |
| Northern Kissi | `kqs` | Latn | tone | 3 | rules | a word list with tone |
| Northern Luri | `lrc` | Arab | unwritten vowels, stress (not described), short vowels (in part) | 3 | rules | which clusters have the schwa |
| Northern Mansi | `mns` | Cyrl | vowel length (in part), consonant quality (in part), unwritten vowels (in part) | 1 | rules with stress |  |
| Northern Ndebele | `nde` | Latn | tone, consonant quality (by rule) | 3 | rules with stress | a word list with tone |
| Northern Ngbandi | `ngb` | Latn | tone | 3 | rules | a word list with tone |
| Northern Oaxaca Nahuatl | `nhy` | Latn | vowel length, glottal stop | 3 | rules with stress | a letter table for this variety |
| Northern Pastaza Quichua | `qvz` | Latn | nothing | 1 | rules with stress | full letter table |
| Northern Qiandong Miao | `hea` | Latn | tone (by rule) | 1 | rules with tone | a word list to measure it |
| Northern Sotho | `nso` | Latn | tone, vowel quality, stress (by rule) | 3 | rules with stress | a word list with tone and vowel height |
| Northern Sámi | `se` | Latn | long consonants, vowel length | 3 | rules with stress | a word list with long consonants and vowel length |
| Northern Tepehuan | `ntp` | Latn | stress (not described), consonant quality (by rule) | 2 | rules with stress | letter table |
| Northern Tiwa | `twf` | Latn | tone, stress | 3 | rules with stress and tone | a word list with tone |
| Northern Tlaxiaco Mixtec | `xtn` | Latn | tone | 3 | rules with tone | a word list with tone |
| Northern Tujia | `tji` | Latn | nothing | 1 | rules with tone | a word list to measure it |
| Northern Wè | `wob` | Latn | tone, consonant quality (by rule) | 3 | rules with tone |  |
| Norwegian Bokmål | `nb` | Latn | vowel length (by rule), stress (in part), tone, silent letters (in part) | 3 | lexicon and letter model | loans and names; compounds |
| Norwegian Nynorsk | `nn` | Latn | stress (by rule), vowel length (in part), pitch accent, vowel quality | 3 | rules with stress; word list | a fallback on the Bokmål word list and model; a compound splitter |
| Novial | `nov` | Latn | stress (by rule) | 2 | rules with stress |  |
| Nsenga | `nse` | Latn | tone, vowel length (in part) | 3 | rules with tone | a word list with tone |
| Ntcham | `bud` | Latn | tone | 3 | rules with tone | a word list with tone |
| Nuer | `nus` | Latn | tone, vowel length (in part), consonant quality (in part) | 3 | rules | a word list with tone |
| Nukna | `klt` | Latn | stress (not described) | 2 | rules | number words |
| Nukuoro | `nkr` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Numanggang | `nop` | Latn | stress | 3 | rules | a word list with stress |
| Nung | `nut` | Latn | nothing | 1 | rules with tone | a word list; number words in this spelling |
| Nupe | `nup` | Latn | tone (in part) | 1 | rules with tone | a word list with tones |
| Nyabwa | `nwb` | Latn | tone (in part) | 1 | rules with tone | a word list to measure it |
| Nyakyusa | `nyy` | Latn | consonant quality (by rule), vowel quality (in part) | 1 | rules with stress | a word list with seven vowels |
| Nyamwezi | `nym` | Latn | tone, vowel quality (in part) | 3 | rules | a word list with tone |
| Nyangumarta | `nna` | Latn | stress (in part) | 2 | rules with stress | a word list to measure it |
| Nyankole | `nyn` | Latn | tone, vowel length | 3 | rules | a word list with tone and vowel length |
| Nyemba | `nba` | Latn | tone | 3 | rules with tone | a word list with tone |
| Nyindrou | `lid` | Latn | nothing | 1 | rules | a table of the letters; number words above 100 |
| Nyole | `nuj` | Latn | tone | 3 | rules | a source for n before k and c |
| Nyoro | `nyo` | Latn | tone | 3 | rules | a word list with tone |
| Nyungwe | `nyu` | Latn | stress (by rule) | 1 | rules with stress | a word list to measure it |
| Nzema | `nzi` | Latn | tone, nasality, vowel quality | 3 | rules with tone | a word list with tone, nasal vowels and vowel quality |
| Nǀuu | `ngh` | Latn | tone, schwa | 3 | rules | an open list of the letters |
| O'odham | `ood` | Latn | stress (by rule) | 1 | rules with stress | a file of its own for the spelling of Sonora |
| Obolo | `ann` | Latn | tone | 3 | rules with tone | a word list with tone |
| Occitan | `oc` | Latn | stress (by rule), silent letters (by rule) | 2 | rules with stress | the other dialects |
| Ocotepec Mixtec | `mie` | Latn | tone, stress (not described), nasality (by rule) | 3 | rules with tone | phonology of the town |
| Ogea (Erima) | `eri` | Latn | nasality, consonant quality, stress (not described) | 3 | rules | a description of the sounds |
| Ojitlán Chinantec | `chj` | Latn | tone | 3 | rules with tone | a word list with tone |
| Okanagan | `oka` | Latn | stress (by rule) | 2 | rules with stress | where the stress falls without an accent |
| Okiek | `oki` | Latn | tone, vowel quality, vowel length | 3 | rules | a word list with tone, vowel quality and vowel length |
| Oksapmin | `opm` | Latn | schwa, tone | 3 | rules | a word list with ə and tone |
| Old Church Slavonic | `cu` | Cyrl, Glag | stress (not described), unwritten vowels (in part) | 2 | rules |  |
| Old East Slavic | `orv` | Cyrl | stress | 3 | rules | a word list with stress |
| Old English | `ang` | Latn | vowel length, consonant quality (in part), stress (by rule) | 3 | rules with stress | a word list with vowel length |
| Old French | `fro` | Latn | vowel quality | 3 | rules with stress | a word list with vowel quality |
| Old Frisian | `ofs` | Latn | vowel length, consonant quality | 3 | rules with stress | a word list with vowel length |
| Old High German | `goh` | Latn | vowel length (in part) | 2 | rules with stress | a dictionary with length marks |
| Old Irish | `sga` | Latn | consonant quality | 3 | rules with stress | a list of forms with sounds |
| Old Japanese | `ojp` | Latn | nothing | 1 | rules | words for 60, 90 and compound numbers |
| Old Javanese | `kaw` | Latn | stress (by rule), schwa (in part) | 2 | rules with stress |  |
| Old Latin | `itc-ola` | Latn | vowel length, consonant quality (by rule), long consonants | 3 | rules with stress | a word list with vowel length and long consonants |
| Old Norse | `non` | Latn | nothing | 1 | rules with stress | compound seams for g and stress |
| Old Norse (Younger Futhark) | `non-runr` | Latn, Runr | consonant quality, vowel quality | 3 | rules with stress; word list | a word list with vowel quality |
| Old Polish | `zlw-opl` | Latn | vowel length, nasality, vowel quality, consonant quality (in part) | 3 | rules with stress | normalised spelling for manuscript text |
| Old Saxon | `osx` | Latn | vowel length (in part), consonant quality (by rule) | 2 | rules with stress | a dictionary with length marks |
| Old Spanish | `osp` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Old Tupi | `tpw` | Latn | nothing | 2 | rules with stress | the spellings of the missionaries |
| Olo | `ong` | Latn | vowel quality | 3 | rules with stress | a word list with vowel quality |
| Oneida | `one` | Latn | stress (in part) | 2 | rules with stress and tone | a word list to measure it |
| Ono | `ons` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Orizaba Nahuatl | `nlv` | Latn | vowel length in plain spelling | 1 | rules with stress | a list of numbers |
| Orokaiva | `okv` | Latn | stress (not described), nasality | 3 | rules | a word list with nasal vowels |
| Oromo | `om` | Latn | pitch accent | 3 | rules with stress | a source for the accent |
| Osage | `osa` | Latn, Osge | stress, vowel length | 3 | rules with stress | a word list with stress and vowel length |
| Oscan | `osc` | Latn, Ital | stress (by rule), vowel length (in part) | 1 | rules with stress | number words |
| Ossetian | `os` | Cyrl | stress (by rule) | 2 | rules with stress | phrase stress: needs the sentence |
| Otuho | `lot` | Latn | vowel quality, long consonants, glottal stop, tone | 3 | rules | a word list with vowel quality, long consonants and the glottal stop |
| Ozumacín Chinantec | `chz` | Latn | nothing | 1 | rules with tone | a word list to measure it |
| Paamese | `pma` | Latn | stress, vowel length (in part) | 3 | rules | a word list with stress and vowel length |
| Pacoh | `pac` | Latn | consonant quality (by rule) | 1 | rules with stress | values of ie uo |
| Paiwan | `pwn` | Latn | stress (in part) | 2 | rules with stress | which words have a root of one syllable |
| Pakpak Batak | `btd` | Latn | e and ɛ in plain spelling, stress | 2 | rules | a list of numbers |
| Palatine German | `pfl` | Latn | vowel length, spelling not fixed | 3 | rules with stress | a word list with vowel length |
| Palauan | `pau` | Latn | schwa, stress (in part) | 3 | rules with stress | a word list with ə |
| Pana | `pnz` | Latn | nothing | 1 | rules with tone | a word list with tone |
| Pangasinan | `pag` | Latn | stress (in part), schwa (in part) | 2 | rules with stress | a dictionary with ë |
| Pangutaran Sama | `slm` | Latn | nothing | 2 | rules with stress | a list of loans |
| Pannonian Rusyn | `rsk` | Cyrl | stress (by rule) | 1 | rules with stress |  |
| Papantla Totonac | `top` | Latn | vowel length, glottal stop | 3 | rules with stress | a word list with vowel length and the glottal stop |
| Papiamento | `pap` | Latn | stress (in part), pitch accent | 3 | rules with stress | stress of words in -el -en -er |
| Papuan Malay | `pmy` | Latn | stress (in part) | 2 | rules with stress; word list | a word list with stress |
| Paranan | `prf` | Latn | stress, glottal stop (in part) | 3 | rules with stress | a word list with stress and the glottal stop |
| Paresi | `pab` | Latn | stress, nasality | 3 | rules | a word list with nasal vowels |
| Patep | `ptp` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Paĩ Tavyterã | `pta` | Latn | nasality (by rule) | 1 | rules with stress | reach of the harmony |
| Pele-Ata | `ata` | Latn | stress | 3 | rules | a word list with stress |
| Pennsylvania German | `pdc` | Latn | vowel length (in part), stress (by rule) | 1 | rules with stress | long vowels before one final consonant |
| Piapoco | `pio` | Latn | nasality | 3 | rules with tone | a word list with nasal vowels |
| Picard | `pcd` | Latn | stress (by rule), spelling not fixed | 1 | rules with stress | text in French spelling |
| Pichi | `fpe` | Latn | tone (in part) | 1 | rules with tone | a word list with tone for plain text |
| Piedmontese | `pms` | Latn | vowel quality (in part), stress (in part) | 2 | rules with stress | which e of a closed syllable is open |
| Pijin | `pis` | Latn | stress (not described), consonant quality (by rule) | 2 | rules | a source for the stress |
| Pintupi-Luritja | `piu` | Latn | stress (by rule) | 1 | rules with stress | number words |
| Piratapuyo | `pir` | Latn | tone | 3 | rules with tone | a word list with tone |
| Pisaflores Tepehua | `tpp` | Latn | vowel length, stress, vowel quality | 3 | rules | a word list with vowel length, stress and vowel quality |
| Pitjantjatjara | `pjt` | Latn | nothing | 1 | rules with stress | number words above ten |
| Plapo Krumen ¹ | `ktj` | Latn | not known | 1 | rules with tone | number words |
| Plautdietsch | `pdt` | Latn | stress (in part) | 2 | rules | one spelling for all writers |
| Pnar | `pbv` | Latn | vowel length | 3 | rules with stress |  |
| Pohnpeian | `pon` | Latn | vowel quality, stress (in part) | 3 | rules with stress | a word list with vowel quality |
| Polabian | `pox` | Latn | stress (by rule) | 2 | rules with stress |  |
| Polish | `pl` | Latn | stress (by rule), consonant quality (by rule) | 2 | rules with stress | loans |
| Pontic | `pnt` | Grek | vowel quality (in part) | 1 | rules with stress | no official spelling |
| Popti' | `jac` | Latn | stress (by rule) | 1 | rules with stress | native numbers above 7 |
| Poqomam | `poc` | Latn | stress (by rule) | 1 | rules with stress | numbers above 799 |
| Poqomchi' | `poh` | Latn | stress (by rule) | 1 | rules with stress |  |
| Portuguese | `pt` | Latn | vowel quality, stress (by rule) | 3 | rules with stress and word lists | words with open or closed e o by meaning (sede, colher) |
| Proto-Austronesian | `map-pro` | Latn | stress (by rule) | 2 | rules with stress | number words |
| Proto-Bantu | `bnt-pro` | Latn | nothing | 1 | rules with tone | number words |
| Proto-Celtic | `cel-pro` | Latn | stress (not described) | 2 | rules | number words |
| Proto-Finnic | `urj-fin-pro` | Latn | stress (by rule) | 1 | rules with stress | number words |
| Proto-Germanic | `gem-pro` | Latn | stress (by rule) | 2 | rules with stress | number words |
| Proto-Indo-European | `ine-pro` | Latn | nothing | 1 | rules with stress | number words |
| Proto-Malayo-Polynesian | `poz-pro` | Latn | stress (by rule) | 2 | rules with stress | number words |
| Proto-Norse | `gmq-pro` | Latn, Runr | stress (by rule) | 1 | rules with stress | number words |
| Proto-Semitic | `sem-pro` | Latn | stress (by rule) | 2 | rules with stress | number words |
| Proto-Slavic | `sla-pro` | Latn | nothing | 0 | rules with stress | number words |
| Proto-Turkic | `trk-pro` | Latn | nothing | 0 | rules | number words |
| Proto-Uralic | `urj-pro` | Latn | stress (by rule) | 1 | rules with stress | number words |
| Prussian | `prg` | Latn | stress, vowel length (in part), spelling not fixed | 3 | rules with stress | a word list with stress |
| Pular | `fuf` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Punu | `puu` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Purepecha | `tsz` | Latn | stress | 3 | rules with stress | a word list with stress |
| Pökoot | `pko` | Latn | tone, vowel quality, vowel length (in part) | 3 | rules | a word list with tone and vowel quality |
| Q'anjob'al | `kjb` | Latn | stress (by rule) | 1 | rules with stress | native numbers 381 to 399 and above 400 |
| Q'eqchi' | `kek` | Latn | stress (in part) | 2 | rules with stress | a list of the clitics |
| Qaqet | `byx` | Latn | stress (not described), vowel quality | 3 | rules | a word list with vowel quality |
| Quechua | `qu` | Latn | vowel quality (by rule), stress (by rule) | 2 | rules with stress |  |
| Quenya | `qya` | Latn | nothing | 2 | rules with stress |  |
| Querétaro Otomi | `otq` | Latn | tone, stress | 3 | rules with tone | a word list with tone |
| Quileute | `qui` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Quioquitani Zapotec | `ztq` | Latn | tone | 3 | rules | a word list with tone |
| Rangi | `lag` | Latn | tone, vowel quality | 3 | rules with tone | the value of ˆ |
| Rapa Nui | `rap` | Latn | vowel length (in part) | 2 | rules with stress | texts without macrons |
| Rawa | `rwo` | Latn | stress | 3 | rules | a word list with stress |
| Rawang | `raw` | Latn | nothing | 1 | rules with tone | a word list with tone |
| Rejang | `rej` | Latn | schwa (in part), vowel quality | 3 | rules with stress | a word list with vowel quality |
| Rembarrnga | `rmb` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Rendille | `rel` | Latn | tone | 2 | rules with tone | a word list with tone |
| Rennellese | `mnv` | Latn | vowel length (in part) | 0 | rules | a word list to measure it |
| Rikbaktsa | `rkb` | Latn | unwritten vowels (by rule), stress | 3 | rules | a word list with stress |
| Rinconada Bikol | `bto` | Latn | stress, vowel length, glottal stop (in part) | 3 | rules with stress | a word list with stress and vowel length |
| Ringgou | `rgu` | Latn | glottal stop (in part) | 1 | rules with stress | a word list to measure it |
| Rohingya | `rhg` | Latn, Rohg | nothing | 1 | rules with tone | a source for the letters š ṛ ṭ ḍ of printed texts |
| Romagnol | `rgn` | Latn | spelling not fixed (in part) | 2 | rules with stress | number words |
| Romani | `rom` | Latn | stress (in part), consonant quality (by rule) | 2 | rules with stress | a stress list of loans |
| Romanian | `ro` | Latn | stress, consonant quality (in part) | 3 | rules with stress | stress of verbs and nouns of the same spelling |
| Romansh | `rm` | Latn | stress (in part), vowel quality, consonant quality (in part) | 3 | rules with stress | pronunciation guide for Rumantsch Grischun |
| Romblomanon | `rol` | Latn | stress, glottal stop | 3 | rules with stress | a word list with stress and the glottal stop |
| Ronga | `rng` | Latn | tone | 3 | rules with stress and tone | a word list with tone |
| Rotokas | `roo` | Latn | nothing | 2 | rules with stress | a word list to measure it |
| Rotuman | `rtm` | Latn | vowel length, vowel quality (in part) | 3 | rules with stress | a word list with vowel length |
| Roviana | `rug` | Latn | stress (in part) | 2 | rules with stress | a word list with parts |
| Rundi | `run` | Latn | tone, vowel length | 3 | rules with tone | a word list with tone and vowel length |
| Russian | `ru` | Cyrl | stress, vowel quality (by rule), consonant quality (by rule) | 3 | lexicon with sentence model | names and new words |
| Rusyn | `rue` | Cyrl | stress | 3 | rules with stress | a word list with stress |
| Rutul | `rut` | Cyrl | stress (in part) | 2 | rules with stress | a word list to measure it |
| Réunion Creole | `rcf` | Latn | spelling not fixed, stress (not described) | 2 | rules | a source for stress and for en before a consonant |
| Sa'a | `apb` | Latn | vowel length (in part) | 1 | rules | a word list to measure it |
| Saafi-Saafi | `sav` | Latn | stress (in part), vowel length (by rule) | 2 | rules with stress | a word list with stress |
| Saamia | `lsm` | Latn | tone, vowel length (in part) | 3 | rules | a word list with tone |
| Sabaot | `spy` | Latn | tone, vowel quality (in part), consonant quality (by rule) | 3 | rules | a word list with tone |
| Safaliba | `saf` | Latn | tone, glottal stop | 3 | rules with tone | a word list with tone and the glottal stop |
| Safeyoka | `apz` | Latn | tone | 3 | rules | a word list with tone |
| Saho | `ssy` | Latn | pitch accent | 3 | rules with stress | a word list with accent |
| Saint Lucian Creole | `acf` | Latn | stress (by rule) | 1 | rules with stress | share of h for j |
| Sakapulteko | `quv` | Latn | stress (by rule) | 1 | rules with stress |  |
| Sakizaya | `szy` | Latn | unwritten vowels (by rule) | 2 | rules with stress | a rule for the unwritten ə |
| Salar | `slr` | Latn | consonant quality (by rule) | 1 | rules with stress | a source for voicing in suffixes |
| Saliba | `sbe` | Latn | glottal stop (by rule) | 2 | rules with stress | stress of long words |
| Salt-Yui | `sll` | Latn | tone, stress (not described) | 3 | rules | a word list with tone |
| Sam | `snx` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Sambal | `xsb` | Latn | vowel length, glottal stop | 3 | rules with stress | a word list with vowel length and the glottal stop |
| Samburu | `saq` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Samoan | `sm` | Latn | glottal stop (in part), vowel length (in part), stress (by rule) | 3 | rules with stress | words outside the list in texts without glottal stop and macron |
| Samogitian | `sgs` | Latn | stress (by rule), tone | 3 | rules with stress | a word list with tone |
| San Blas Guna | `cuk` | Latn | consonant quality, vowel length, stress (by rule) | 3 | rules with stress | a word list with vowel length |
| San Juan Atzingo Popoloca | `poe` | Latn | tone, stress (not described) | 3 | rules with tone | a word list with tone |
| San Juan Colorado Mixtec | `mjc` | Latn | stress, tone (in part), nasality (by rule) | 3 | rules with tone | a word list with stress |
| San Luis Temalacayuca Popoloca | `pps` | Latn | tone, stress | 3 | rules with tone | a word list with tone |
| San Marcos Tlacoyalco Popoloca | `pls` | Latn | tone, vowel length, stress | 3 | rules | a word list with tone and vowel length |
| San Mateo del Mar Huave | `huv` | Latn | tone (in part) | 1 | rules with stress | numbers above 100 |
| San Pedro Amuzgos Amuzgo | `azg` | Latn | tone | 3 | rules with tone | a word list with tone |
| Sanapaná | `spn` | Latn | stress (not described), vowel length | 3 | rules | a word list with vowel length |
| Sango | `sg` | Latn | vowel quality | 3 | rules with tone | which e o are open |
| Saniyo-Hiyewe | `sny` | Latn | stress (by rule) | 2 | rules with stress | number words |
| Sankaran Maninka | `msc` | Latn | tone | 3 | rules | a word list with tone |
| Santa Teresa Cora | `cok` | Latn | stress (not described), tone | 3 | rules with stress | a word list with tone |
| Santali | `sat` | Olck | stress (by rule), consonant quality (by rule) | 2 | rules with stress | stress of loans |
| Sar | `mwm` | Latn | nothing | 1 | rules with tone | a word list with tone |
| Saramaccan | `srm` | Latn | tone, consonant quality | 3 | rules with tone | a word list with tone |
| Sarangani Blaan | `bps` | Latn | stress, vowel quality | 3 | rules with stress | a list of suffixes |
| Sarangani Manobo | `mbs` | Latn | glottal stop (in part) | 2 | rules with stress | exceptions to the stress rule |
| Sardinian ¹ | `sc` | Latn | stress (in part), consonant quality (by rule) | 2 | rules with stress | the Campidanese reading |
| Sasak | `sas` | Latn | schwa, vowel quality, glottal stop | 3 | rules with stress | a word list with ə, vowel quality and the glottal stop |
| Sassarese | `sdc` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Saterland Frisian | `stq` | Latn | nothing | 2 | rules with stress |  |
| Scots | `sco` | Latn | vowel length (by rule), spelling not fixed, stress (in part) | 2 | rules with stress; word list | words with voiced s or th inside |
| Scottish Gaelic | `gd` | Latn | unwritten vowels (by rule), silent letters (by rule), consonant quality (by rule), stress (by rule) | 2 | rules with stress | the dialects differ; a word list of one dialect |
| Secoya | `sey` | Latn | nasality (in part), stress (by rule) | 1 | rules with stress | a file for the Peruvian values |
| Seediq | `trv` | Latn | unwritten vowels (by rule) | 2 | rules with stress | a word for zero |
| Seimat | `ssg` | Latn | nasality | 3 | rules | a word list with nasal vowels |
| Selaru | `slu` | Latn | stress (in part), consonant quality (by rule), vowel quality (by rule) | 2 | rules with stress | a word list to measure it |
| Selayarese | `sly` | Latn | stress (by rule), vowel quality (by rule), vowel length (by rule), nasality (by rule) | 2 | rules with stress | a word list to measure it |
| Selee | `snw` | Latn | tone, nasality (by rule) | 3 | rules with tone | a word list with tone |
| Selepet | `spl` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Sena | `seh` | Latn | tone | 3 | rules with stress | a word list with tone |
| Senhaja de Srair | `sjs` | Latn | consonant quality (by rule), stress (not described) | 2 | rules | the words with emphatic r |
| Sepik Iwam | `iws` | Latn | stress (not described) | 2 | rules | a word list to measure it |
| Serbian | `sr` | Cyrl | stress, vowel length, pitch accent | 3 | rules with stress list | accent of words outside the list |
| Serer | `srr` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Seri | `sei` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Seychelles Creole | `crs` | Latn | stress (by rule) | 1 | rules with stress | number words |
| Shambala | `ksb` | Latn | tone, vowel quality | 3 | rules | a word list with tone and vowel quality |
| Sharanahua | `mcd` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Shatt | `shj` | Latn | tone | 3 | rules | a word list with tone |
| Shawi | `cbt` | Latn | stress (in part) | 2 | rules | a source for the stress |
| Shilluk | `shk` | Latn | tone, vowel length, consonant quality (by rule) | 3 | rules | a word list with tone and vowel length |
| Shipibo-Konibo | `shp` | Latn | stress (in part), nasality (by rule) | 2 | rules with stress | numbers above 10 |
| Shona | `sn` | Latn | tone, stress (by rule) | 3 | rules with stress | a word list with tone |
| Shor | `cjs` | Cyrl | stress (not described), consonant quality (by rule) | 2 | rules | a source for the stress |
| Shuar | `jiv` | Latn | nasality, stress | 3 | rules with stress | a word list with nasal vowels |
| Shughni | `sgh` | Cyrl | stress (in part) | 2 | rules with stress | a list of endings without stress |
| Siberian Tatar | `sty` | Cyrl | stress | 2 | rules | a word list; number words |
| Sicilian | `scn` | Latn | stress (in part), long consonants (by rule), consonant quality (in part) | 2 | rules with stress | which z is dz |
| Sidaama | `sid` | Latn | pitch accent (by rule) | 2 | rules with stress | a source for the pitch accent |
| Silesian | `szl` | Latn | vowel quality (in part) | 1 | rules with stress |  |
| Sinaugoro | `snc` | Latn | vowel quality (by rule) | 1 | rules with stress | a word list to measure it |
| Sindarin | `sjn` | Latn | nothing | 2 | rules with stress |  |
| Sinte Romani | `rmo` | Latn | stress (not described), vowel length | 3 | rules | a word list with vowel length |
| Sio | `xsi` | Latn | vowel length | 3 | rules with stress | a letter table |
| Siona | `snn` | Latn | vowel length, nasality (in part) | 3 | rules | a word list with vowel length |
| Sipakapense | `qum` | Latn | stress (by rule), unwritten vowels (by rule) | 2 | rules with stress | numbers above 100 |
| Siriano | `sri` | Latn | tone, stress | 3 | rules with tone | a word list with tone |
| Sirionó | `srq` | Latn | schwa, stress | 3 | rules | a word list with ə and stress |
| Siroi | `ssd` | Latn | stress, glottal stop, consonant quality | 3 | rules | a word list with stress and the glottal stop |
| Siwu | `akp` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Skolt Sámi | `sms` | Latn | vowel quality | 3 | rules with stress | a word list with vowel quality |
| Slavey | `xsl` | Latn | nothing | 1 | rules with tone | number words |
| Slovak | `sk` | Latn | consonant quality (by rule), stress (by rule) | 1 | rules with stress | soft or hard consonant before e in loans |
| Slovenian | `sl` | Latn | stress, vowel quality, schwa, pitch accent | 3 | rules with stress | stress and open e o without the optional lexicon |
| Soga | `xog` | Latn | tone | 3 | rules | any page in Soga or Luganda on the spelling |
| Sogdian | `sog` | Latn | short vowels (in part) | 2 | rules with stress | a dictionary that pairs the script with the transcription |
| Somali | `so` | Latn | pitch accent, vowel quality | 3 | rules | a word list with accent and vowel set |
| Somba-Siawari | `bmu` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Somrai | `sor` | Latn | tone | 3 | rules | a word list with tone |
| Soninke | `snk` | Latn | tone, consonant quality (by rule) | 3 | rules | a word list with tone |
| South Azerbaijani | `azb` | Arab | schwa, vowel quality | 3 | rules into the spelling of `az` | a word list with ə and vowel quality |
| South Bolivian Quechua | `quh` | Latn | stress (by rule) | 2 | rules with stress |  |
| South Bolivian Quechua (spelling before 1984) | `quh-old` | Latn | stress (by rule), consonant quality | 2 | rules into the spelling of `quh` | a description of the older letters |
| South Sámi | `sma` | Latn | vowel quality (in part), vowel length (in part) | 1 | rules with stress | a word list with ï |
| South Tairora | `omw` | Latn | tone | 3 | rules | a word list with tone |
| South Ucayali Ashéninka | `cpy` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Southeastern Puebla Nahuatl | `npl` | Latn | vowel length, glottal stop | 3 | rules with stress | a letter table for this variety |
| Southeastern Tepehuan | `stp` | Latn | consonant quality | 3 | rules with stress | numbers above 100 |
| Southern Altai | `alt` | Cyrl | stress (by rule) | 1 | rules with stress | a source for the stress |
| Southern Bai | `bfs` | Latn | nothing | 1 | rules with tone | a text to read it on |
| Southern Balochi | `bcc` | Latn | short vowels, stress (by rule) | 3 | rules with stress | a source for Makrani texts without short vowels |
| Southern Birifor | `biv` | Latn | tone | 3 | rules | a word list with tone |
| Southern Conchucos Quechua | `qxo` | Latn | consonant quality (in part) | 2 | rules with stress | rules for the older spelling |
| Southern Kam | `kmc` | Latn | nothing | 1 | rules with tone | a word for zero |
| Southern Kisi | `kss` | Latn | tone | 3 | rules with tone | a word list with tone |
| Southern Kurdish | `sdh` | Arab | unwritten vowels, consonant quality | 3 | rules with stress | a word list to test the insertion |
| Southern Ndebele | `nr` | Latn | tone, consonant quality (by rule) | 3 | rules with stress | a word list with tone |
| Southern Nuni | `nnw` | Latn | tone (in part) | 1 | rules with tone | a word list to measure it |
| Southern Oromo | `gax` | Latn | tone, stress, vowel quality (by rule) | 3 | rules | a word list with tone and stress |
| Southern Sotho | `st` | Latn | tone, vowel quality, stress (by rule) | 3 | rules with stress | a word list with tone and vowel height |
| Southern Toussian | `wib` | Latn | tone (in part) | 1 | rules with tone | a word list to measure it |
| Southern Yukaghir | `yux` | Cyrl | unwritten vowels (by rule) | 2 | rules with stress |  |
| Southwest Tanna | `nwi` | Latn | stress (in part), consonant quality (by rule), vowel quality (by rule) | 2 | rules with stress | a word list with stress |
| Spanish | `es` | Latn | stress (by rule) | 2 | rules with stress |  |
| Sranan Tongo | `srn` | Latn | stress (by rule), unwritten vowels | 3 | rules with stress | dropped vowels |
| Standard Moroccan Amazigh | `zgh` | Tfng | consonant quality (by rule) | 1 | rules |  |
| Suau | `swp` | Latn | stress, glottal stop (in part) | 3 | rules | a word list with stress |
| Suba | `sxb` | Latn | tone, vowel quality | 3 | rules | a word list with tone and vowel quality |
| Subiya | `sbs` | Latn | tone, vowel length (by rule) | 3 | rules with stress | a word list with tone |
| Suena | `sue` | Latn | tone, stress (in part) | 3 | rules with stress | a word list with tone |
| Sui | `swi` | Latn | tone (stop syllables) | 1 | rules with tone | a word list |
| Sukuma | `suk` | Latn | tone, vowel quality | 3 | rules | a word list with tone and vowel quality |
| Sumerian | `sux` | Latn | stress (not described), vowel length (not described) | 2 | rules with stress |  |
| Sundanese | `su` | Latn | schwa (in part), stress (by rule) | 2 | rules with stress; word list | words written without the accent of é |
| Supyire | `spp` | Latn | tone (in part), nasality (by rule) | 1 | rules with tone | value of h between vowels |
| Sursurunga | `sgz` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Susu | `sus` | Latn | tone (in part) | 1 | rules with tone | a word list with tone |
| Svan | `sva` | Geor | stress (in part), vowel length (in part) | 2 | rules with stress | dialect word list |
| Swahili | `sw` | Latn | stress (by rule) | 1 | rules with stress |  |
| Swati | `ss` | Latn | tone, consonant quality (by rule) | 3 | rules with stress | a word list with tone |
| Swedish | `sv` | Latn | vowel length (in part), stress (in part), tone (in part), word seams | 3 | lexicon and compound splitter | compounds outside the lexicon |
| Swiss German | `gsw` | Latn | vowel length (in part), spelling not fixed | 2 | rules with stress | texts in looser spellings |
| Sápara | `zro` | Latn | glottal stop | 3 | rules with stress | a word list with the glottal stop |
| Sãotomense | `cri` | Latn | tone, stress, nasality, vowel quality | 3 | rules with stress | a word list with tone, stress and nasal vowels |
| Taabwa | `tap` | Latn | tone, consonant quality (in part) | 3 | rules | a word list with tone |
| Tabasaran | `tab` | Cyrl | stress (by rule) | 1 | rules with stress | nouns with their stress |
| Tabasco Chontal | `chf` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Tacana | `tna` | Latn | stress (not described), glottal stop | 3 | rules with stress | a word list with the glottal stop |
| Tae' | `rob` | Latn | stress (in part) | 2 | rules with stress | a word list to measure it |
| Tagalog | `tl` | Latn | stress, glottal stop | 3 | rules with stress list | stress and final glottal stop of words outside the list |
| Tagin | `tgj` | Latn | tone, stress (not described) | 3 | rules | a full letter table |
| Tahitian | `ty` | Latn | glottal stop (in part), vowel length (in part), stress (by rule) | 3 | rules with stress | words outside the list in texts without glottal stop and length mark |
| Tai Nüa | `tdd` | Tale | tone (in part) | 1 | rules with tone | a word list to measure it |
| Taita | `dav` | Latn | tone, vowel quality | 3 | rules with stress | a word list with tone and vowel quality |
| Tajik | `tg` | Cyrl | stress (in part) | 2 | rules with stress |  |
| Takia | `tbc` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Takuu | `nho` | Latn | nothing | 2 | rules with stress | a word list to measure it |
| Talysh | `tly` | Latn, Cyrl | stress (in part) | 2 | rules with stress | a word list to measure it |
| Tamashek | `tmh` | Latn | stress (not described), vowel quality (by rule) | 2 | rules | the value of ǰ |
| Tangale | `tan` | Latn | tone (in part) | 2 | rules with tone | a word list with tone |
| Tangoa | `tgp` | Latn | consonant quality (by rule) | 1 | rules with stress | a word list to measure it |
| Tarifit | `rif` | Latn | consonant quality (by rule) | 2 | rules |  |
| Tarok | `yer` | Latn | tone | 3 | rules with tone | a word list with tone |
| Tashelhit | `shi` | Latn | nothing | 0 | rules |  |
| Tat | `ttt` | Latn | stress (in part) | 2 | rules | a word list to measure it |
| Tataltepec Chatino | `cta` | Latn | tone | 3 | rules with stress and tone | a word list with tone |
| Tatar | `tt` | Cyrl | consonant quality (by rule), vowel quality (by rule), stress (by rule) | 2 | rules with stress |  |
| Tatar (Latin script) | `tt-latn` | Latn | stress (by rule) | 2 | rules with stress |  |
| Tatuyo | `tav` | Latn | tone, nasality, consonant quality | 3 | rules with tone | a word list with tone and nasal vowels |
| Taupota | `tpa` | Latn | stress (not described), glottal stop (in part) | 2 | rules | a source for the stress |
| Tausug | `tsg` | Latn | vowel length (in part) | 1 | rules with stress | a word list with macrons |
| Tawala | `tbo` | Latn | stress (in part) | 2 | rules with stress |  |
| Tawellemmet | `ttq` | Latn | stress (not described), vowel quality | 3 | rules | a word list with vowel quality |
| Tboli | `tbl` | Latn | stress (in part), consonant quality (by rule) | 2 | rules with stress | a list of suffixes |
| Tecóatl Mazatec | `maa` | Latn | nothing | 1 | rules with tone | numerals 41 to 59 |
| Tedim Chin | `ctd` | Latn | tone, vowel length | 3 | rules | a word list with tone and vowel length |
| Tektiteko | `ttc` | Latn | vowel length | 3 | rules with stress | a word list with vowel length |
| Telefol | `tlf` | Latn | tone | 3 | rules | a word list with tone |
| Tem | `kdh` | Latn | tone (in part) | 1 | rules with tone | number words |
| Temne | `tem` | Latn | tone | 3 | rules with tone | a word list with tone |
| Tenango Otomi | `otn` | Latn | tone, stress, nasality (by rule) | 3 | rules with tone | a word list with tone |
| Tenango Otomi (letters of 1979) | `otn-old` | Latn | tone, stress, nasality (by rule) | 3 | rules with tone | a word list with tone |
| Tenharim | `pah` | Latn | stress (in part) | 2 | rules with stress | a word list to measure it |
| Tepeuxila Cuicatec | `cux` | Latn | tone (not described), vowel length (not described) | 2 | rules | values of the tone marks |
| Tepo Krumen | `ted` | Latn | tone (in part), nasality (by rule) | 1 | rules with tone |  |
| Terena | `ter` | Latn | stress, vowel length (in part), pitch accent | 3 | rules with stress | a word list with accent |
| Ternate | `tft` | Latn | stress (in part), glottal stop | 3 | rules with stress | a list of compounds |
| Teso | `teo` | Latn | tone, vowel quality | 3 | rules | a word list with tone and vowel quality |
| Tetelcingo Nahuatl | `nhg` | Latn | vowel quality (in part), stress (not described) | 2 | rules with stress | a source for the stress |
| Tetum | `tet` | Latn | stress (in part) | 2 | rules with stress | a list of words with final stress |
| Tetun Dili | `tdt` | Latn | stress (in part), vowel quality, glottal stop | 3 | rules with stress | a word list with vowel quality and the glottal stop |
| Tewa | `tew` | Latn | tone, consonant quality (by rule) | 3 | rules with tone | a word list with tone |
| Tewe | `twx` | Latn | tone (in part) | 2 | rules with stress | a word list; number words |
| Tezoatlán Mixtec | `mxb` | Latn | stress (not described), vowel quality, nasality (by rule) | 3 | rules with tone | phonology of the town |
| Ticuna | `tca` | Latn | tone | 3 | rules | a word list with tone |
| Tifal | `tif` | Latn | tone, stress | 3 | rules | a word list with tone and stress |
| Tii | `txq` | Latn | consonant quality (by rule), glottal stop (by rule) | 1 | rules with stress | a word list to measure it |
| Tinputz | `tpz` | Latn | stress, tone | 3 | rules | a word list with stress and tone |
| Tiruray | `tiy` | Latn | glottal stop, schwa | 3 | rules with stress | a list of words that end in a glottal stop |
| Tiv | `tiv` | Latn | tone, vowel quality (in part) | 3 | rules with tone | a word list with tone |
| Tiwi | `tiw` | Latn | stress, unwritten vowels (in part) | 3 | rules | a word list with stress |
| Tlachichilco Tepehua | `tpt` | Latn | vowel length, stress (not described), vowel quality | 3 | rules | the value of v in older texts |
| Tlicho | `dgr` | Latn | nothing | 1 | rules with tone | spelling of the hundreds differs, dictionary against Bible |
| Tlingit | `tli` | Latn | nothing | 1 | rules with tone |  |
| Toba | `tob` | Latn | nothing | 1 | rules with stress | a word list to measure it |
| Toba Batak | `bbc` | Latn | vowel quality (by rule), stress (by rule) | 1 | rules with stress | a word list with stress |
| Tocharian A | `xto` | Latn | stress (not described) | 2 | rules | number words |
| Tocharian B | `txb` | Latn | stress (by rule) | 2 | rules with stress |  |
| Tojolabal | `toj` | Latn | vowel length, stress (in part) | 3 | rules with stress | a word list with vowel length |
| Tok Pisin | `tpi` | Latn | stress (in part) | 2 | rules with stress | a source for the stress |
| Tokelauan | `tkl` | Latn | vowel length (in part) | 3 | rules with stress | a larger word list with macrons |
| Toki Pona | `tok` | Latn | stress (by rule) | 1 | rules with stress |  |
| Tol | `jic` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Tolaki | `lbw` | Latn | stress (by rule) | 2 | rules with stress | a word list to measure it |
| Tonga (Malawi) | `tog` | Latn | tone | 3 | rules | a word list with tone |
| Tonga (Zambia) | `toi` | Latn | tone | 3 | rules | a word list with tone |
| Tongan | `to` | Latn | glottal stop (in part), vowel length (in part), stress (by rule) | 3 | rules with stress | words outside the list in texts without marks; the accent before enclitics |
| Tooro | `ttj` | Latn | vowel length (by rule), nasality (by rule), tone (by rule), consonant quality (by rule) | 1 | rules with stress | movement of the tone in phrases |
| Toposa | `toq` | Latn | vowel quality, tone | 3 | rules with tone | a word list with tone |
| Torres Strait Creole | `tcs` | Latn | stress | 3 | rules | a word list with stress |
| Totontepec Mixe | `mto` | Latn | stress (not described), tone | 3 | rules | a word list with tone |
| Trinitario | `trn` | Latn | stress, unwritten vowels | 3 | rules with stress | a source for the stress |
| Tsafiki | `cof` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Tsakhur | `tkr` | Cyrl | stress (in part), tone (in part) | 2 | rules with stress | a word list to measure it |
| Tsakonian | `tsd` | Grek | consonant quality (in part), spelling not fixed | 1 | rules with stress | a word list to measure it |
| Tsez | `ddo` | Cyrl | stress (by rule), vowel length | 3 | rules with stress | a word list with vowel length |
| Tsimaneʼ | `cas` | Latn | stress (in part), nasality (in part) | 2 | rules with stress | a word list with stress |
| Tsishingini | `tsw` | Latn | vowel quality, tone | 3 | rules with tone | a word list with vowel quality and tone |
| Tsonga | `ts` | Latn | tone, consonant quality (by rule) | 3 | rules with stress | a word list with tone |
| Tsuut'ina | `srs` | Latn | nothing | 1 | rules with tone | numbers between 101 and 999 |
| Tswa | `tsc` | Latn | tone | 3 | rules with tone | a word list with tone; the values of the compounds |
| Tswana | `tn` | Latn | tone, vowel quality, stress (by rule) | 3 | rules with stress | a word list with tone and vowel height |
| Tucano | `tuo` | Latn | tone (in part), nasality, consonant quality | 3 | rules with tone | a word list with nasal vowels |
| Tumbuka | `tum` | Latn | tone (by rule), spelling not fixed | 1 | rules with stress | which spelling a text uses |
| Tumulung Sisaala | `sil` | Latn | tone, vowel quality | 3 | rules with tone | a word list with tone and vowel quality |
| Tumzabt | `mzb` | Latn | stress (not described) | 2 | rules | a description of the sounds |
| Tundra Nenets | `yrk` | Cyrl | schwa, vowel length, vowel quality, stress (in part) | 3 | rules with stress | a word list with ə, vowel length and vowel quality |
| Tundra Yukaghir | `ykg` | Cyrl | nothing | 2 | rules with stress | a word list to measure it |
| Tungag | `lcm` | Latn | nothing | 1 | rules with stress | a word list to measure it |
| Tupuri | `tui` | Latn | tone | 3 | rules with tone | a word list with tone |
| Turkana | `tuv` | Latn | vowel quality (by rule), tone | 3 | rules | a word list with tone |
| Turkish | `tr` | Latn | stress (in part), vowel length (in part) | 2 | rules with stress and word lists | loans with long vowels |
| Turkmen | `tk` | Latn | vowel length, stress (by rule) | 3 | rules with stress | a word list with vowel length |
| Tuvaluan | `tvl` | Latn | long consonants (in part), vowel length (in part) | 2 | rules with stress | a word list with length |
| Tuvan | `tyv` | Cyrl | stress (by rule), pitch accent (in part) | 2 | rules with stress |  |
| Tuwali Ifugao | `ifk` | Latn | vowel length, stress | 3 | rules with stress | a word list with vowel length |
| Tuyuca | `tue` | Latn | nasality | 3 | rules with stress | a word list with nasal vowels |
| Tyap | `kcg` | Latn | tone | 3 | rules with tone | a word list with tone |
| Tz'utujil | `tzj` | Latn | stress (by rule) | 1 | rules with stress | numbers above 20 |
| Tzeltal | `tzh` | Latn | glottal stop (by rule), consonant quality (by rule) | 2 | rules with stress | numbers above 400 |
| Tzotzil | `tzo` | Latn | stress (by rule) | 1 | rules with stress |  |
| Tày | `tyz` | Latn | nothing | 1 | rules with tone | number words in the spelling |
| Tẹẹ | `tkq` | Latn | middle tone | 2 | rules with tone | a list of numbers |
| Uab Meto | `aoz` | Latn | vowel quality (by rule), glottal stop (by rule) | 2 | rules with stress | words for the other dialects |
| Uare | `ksj` | Latn | nasality (by rule) | 1 | rules | a source for the stress |
| Ubykh | `uby` | Cyrl | stress (by rule) | 2 | rules with stress |  |
| Udi | `udi` | Cyrl | consonant quality (by rule) | 2 | rules with stress | a word list for Nizh and Vartashen apart |
| Udmurt | `udm` | Cyrl | stress (by rule), vowel quality | 3 | rules with stress | a rule that sees the negative verb |
| Uduk | `udu` | Latn | tone | 3 | rules | a word list with tone |
| Uilta | `oaa` | Cyrl | nothing | 1 | rules | a native word for 0 |
| Ukrainian | `uk` | Cyrl | stress | 3 | rules with stress lists | stress that moves in the forms of a word |
| Ulwa | `ulw` | Latn | stress (in part) | 2 | rules with stress | the southern numbers 16 to 19 |
| Umbrian | `xum` | Latn, Ital | vowel length, stress (by rule) | 3 | rules with stress | value of ř and ç is disputed |
| Umbu-Ungu | `ubu` | Latn | stress, consonant quality (by rule) | 3 | rules with stress | a word list with stress |
| Umbundu | `umb` | Latn | tone, nasality (in part) | 3 | rules with tone | a word list with tone; texts without the tilde |
| Uneapa | `bbn` | Latn | nothing | 1 | rules with stress | number words |
| Upper Guinea Crioulo | `pov` | Latn | stress (in part), nasality (by rule) | 2 | rules with stress | rules across words |
| Upper Sorbian | `hsb` | Latn | stress (in part) | 2 | rules with stress | a list of loans with stress |
| Ura | `uro` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Urarina | `ura` | Latn | pitch accent, nasality | 3 | rules | a word list with accent and nasal vowels |
| Urhobo | `urh` | Latn | tone | 3 | rules with tone | a word list with tone |
| Uri | `uvh` | Latn | vowel length, stress (in part) | 3 | rules with stress | a word list with vowel length |
| Urim | `uri` | Latn | vowel length, schwa, stress | 3 | rules | a word list with vowel length and ə |
| Usan | `wnu` | Latn | schwa, stress (not described) | 3 | rules | a word list with ə |
| Usarufa | `usa` | Latn | tone | 3 | rules with tone | a word list with tone |
| Uspanteko | `usp` | Latn | tone (in part), stress (by rule) | 1 | rules with stress and tone |  |
| Uyghur | `ug` | Arab | vowel quality (by rule), consonant quality (by rule), stress (by rule) | 2 | rules with stress |  |
| Uyghur (Cyrillic) | `ug-cyrl` | Cyrl | stress (not described) | 2 | rules into the spelling of `ug` |  |
| Uyghur (Latin script) | `ug-latn` | Latn | stress (by rule), spelling not fixed | 2 | rules with stress | alphabet chosen for the whole text |
| Uzbek | `uz` | Latn | stress (by rule), vowel quality (by rule) | 2 | rules with stress | Russian loans |
| U̠t-Ma'in | `gel` | Latn | tone | 3 | rules with tone | a word list with tone |
| Venda | `ve` | Latn | tone, stress (by rule) | 3 | rules with stress | a word list with tone |
| Venetian | `vec` | Latn | stress (in part), vowel quality, consonant quality (in part) | 3 | rules with stress | a word list with vowel quality |
| Veps | `vep` | Latn | consonant quality (by rule) | 1 | rules with stress | a list of stems with a hard consonant before i e |
| Vietnamese | `vi` | Latn | nothing | 0 | syllable rules with tone | loans and names |
| Vitu | `wiv` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Vlax Romani | `rmy` | Latn | stress (by rule), spelling not fixed | 2 | rules with stress | stress of loans |
| Volapük | `vo` | Latn | consonant quality (by rule), stress (by rule) | 1 | rules with stress |  |
| Votic | `vot` | Latn | vowel quality (in part) | 1 | rules with stress | morphology of genitives and plurals |
| Vunjo | `vun` | Latn | tone, vowel quality | 3 | rules | a word list with tone and vowel quality |
| Vwanji | `wbi` | Latn | tone | 3 | rules with stress | value of mh nh ng'h |
| Võro | `vro` | Latn | vowel length, consonant quality (by rule), schwa, glottal stop (in part) | 3 | rules with stress | a word list with vowel length and ə |
| Wa | `prk` | Latn | vowel quality (in part) | 2 | rules | a word list |
| Waama | `wwa` | Latn | tone | 3 | rules with tone | a word list with tone |
| Waffa | `waj` | Latn | stress | 3 | rules | a word list with stress |
| Wagi (Madang) | `fad` | Latn | stress (not described) | 2 | rules | number words |
| Waigali | `wbk` | Latn | stress (not described), spelling not fixed | 2 | rules | a spelling in use |
| Waima | `rro` | Latn | stress (in part), consonant quality (by rule) | 2 | rules with stress | a word list with stress |
| Waimaha | `bao` | Latn | tone, stress | 3 | rules with tone | a word list with tone |
| Wallisian | `wls` | Latn | vowel length (in part), glottal stop (in part) | 3 | rules with stress | a larger word list with vowel length |
| Walloon | `wa` | Latn | vowel length (in part), stress (by rule) | 1 | rules with stress | length of i u ou |
| Walmajarri | `wmt` | Latn | consonant quality (by rule) | 1 | rules with stress | a word list to measure it |
| Walser German | `wae` | Latn | stress | 3 | rules | a word list with stress |
| Wampis | `hub` | Latn | nasality, vowel quality, stress | 3 | rules with stress | a word list with nasal vowels and vowel quality |
| Wandala | `mfi` | Latn | tone, schwa | 3 | rules with tone | where e is ə |
| Wantoat | `wnc` | Latn | vowel quality, schwa, stress | 3 | rules | a word list with vowel quality and ə |
| Waorani | `auc` | Latn | nasality (in part) | 1 | rules with stress | a word list with nasal vowels |
| Waray | `war` | Latn | stress (in part), glottal stop (in part) | 3 | rules with stress | words outside the root list |
| Warlpiri | `wbp` | Latn | stress (by rule) | 1 | rules with stress | number words |
| Warwar Feni | `hrw` | Latn | glottal stop, stress, vowel quality | 3 | rules | a word list with the glottal stop and vowel quality |
| Waskia | `wsk` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Wauja | `wau` | Latn | stress (in part) | 2 | rules with stress | a word list with stress |
| Wayuu | `guc` | Latn | nothing | 2 | rules with stress | value of the vowels by region |
| Wedau | `wed` | Latn | stress (not described) | 2 | rules | a rule for stress |
| Weenhayek | `mtp` | Latn | stress (in part) | 2 | rules with stress | a list of the unstressed endings |
| Welsh | `cy` | Latn | vowel length (by rule), stress (by rule) | 2 | rules with stress; word list | loans with a short vowel |
| Welsh (South) | `cy-south` | Latn | vowel length, consonant quality (by rule), vowel quality | 3 | rules with stress; word list | a word list with vowel length and vowel quality |
| Weri | `wer` | Latn | tone (in part), stress (by rule) | 2 | rules with stress | a word list with tone |
| West Albay Bikol | `fbl` | Latn | stress (by rule) | 2 | rules | number words |
| West Coast Bajau | `bdr` | Latn | schwa | 3 | rules with stress | a word list with ə |
| West Flemish | `vls` | Latn | vowel quality, stress (in part) | 3 | rules with stress | a word list with vowel quality |
| West Frisian | `fy` | Latn | vowel quality (in part), vowel length (by rule), stress (by rule) | 2 | rules with stress | a word list with the broken vowels |
| West Kewa | `kew` | Latn | tone, stress, nasality, consonant quality (by rule) | 3 | rules | a word list with tone and nasal vowels |
| West Makian | `mqs` | Latn | stress (by rule), schwa (in part) | 1 | rules with stress | words with irregular stress |
| West-Central Limba | `lia` | Latn | tone | 3 | rules | a word list with tone |
| Western Apache | `apw` | Latn | nothing | 1 | rules with tone | a source for the stress |
| Western Balochi | `bgn` | Latn | stress (by rule), short vowels | 3 | rules with stress | rules for the Arabic letters |
| Western Bolivian Guaraní | `gnw` | Latn | stress (not described), nasality (in part) | 2 | rules | a source for the stress |
| Western Dani | `dnw` | Latn | vowel quality (in part) | 2 | rules | a word list |
| Western Huasteca Nahuatl | `nhw` | Latn | vowel length, consonant quality (by rule) | 3 | rules with stress | long vowels |
| Western Niger Fulfulde ¹ | `fuh` | Latn | not known | 1 | rules | number words above 2000 |
| Western Subanon | `suc` | Latn | stress (not described) | 2 | rules with stress | a rule or list for stress |
| White Hmong | `mww` | Latn | tone (by rule) | 1 | rules with tone | whether speakers change more tones than they write |
| Whitesands | `tnp` | Latn | vowel length, consonant quality, stress (by rule) | 3 | rules with stress | a word list with vowel length, k and x |
| Wik-Mungkan | `wim` | Latn | stress | 3 | rules | a word list with stress |
| Wiru | `wiu` | Latn | pitch accent | 3 | rules with stress | a word list with accent |
| Wiyot | `wiy` | Latn | pitch accent | 3 | rules with stress | a word list with accent |
| Wolio | `wlo` | Latn | consonant quality, stress (in part) | 3 | rules with stress | a word list to measure it |
| Wolof | `wo` | Latn | consonant quality (by rule), vowel quality (by rule), stress (by rule) | 1 | rules with stress | French words in French spelling |
| Worrorra | `wro` | Latn | stress (in part) | 2 | rules with stress | a word list to measure it |
| Wounaan | `noa` | Latn | nothing | 2 | rules with stress | a word list to measure it |
| Wu | `wuu` | Latn | tone (by rule) | 1 | rules with tone | Chinese characters are not read; the second kind of sandhi |
| Wuvulu-Aua | `wuv` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Xavante | `xav` | Latn | vowel length, spelling not fixed | 3 | rules | a word list with vowel length |
| Xhosa | `xh` | Latn | tone, stress (by rule) | 3 | rules with stress | a word list with tone |
| Xicotepec Totonac | `too` | Latn | tone (in part) | 2 | rules with stress | a word list to measure it |
| Xinka | `xin` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Xong | `mmr` | Latn | consonant quality (in part) | 1 | rules with tone | a word for zero |
| Yabem | `jae` | Latn | tone (in part), stress | 3 | rules with tone | a word list with stress |
| Yagua | `yad` | Latn | tone | 3 | rules with tone | official letter table |
| Yakan | `yka` | Latn | glottal stop (in part), consonant quality (in part), stress (by rule) | 2 | rules with stress | a list of prefixes |
| Yakkha | `ybh` | Latn | stress (by rule) | 2 | rules with stress | spelling rules of the Devanagari books |
| Yakut | `sah` | Cyrl | nasality, stress (in part) | 3 | rules with stress | a list of loans |
| Yale | `nce` | Latn | stress | 3 | rules | a word list with stress |
| Yalunka | `yal` | Latn | tone (in part) | 1 | rules | a word list to measure it |
| Yamba | `yam` | Latn | tone | 3 | rules with tone |  |
| Yaminahua | `yaa` | Latn | tone, glottal stop, consonant quality | 3 | rules | a word list with tone and the glottal stop |
| Yan-nhaŋu | `jay` | Latn | nothing | 1 | rules with stress | a word list to measure it |
| Yanesha' | `ame` | Latn | stress, vowel length | 3 | rules | a word list with stress and vowel length |
| Yangben | `yav` | Latn | vowel quality | 3 | rules with tone |  |
| Yanomamö | `guu` | Latn | nasality (in part), schwa | 3 | rules | a word list with nasal vowels and ə |
| Yanyuwa | `jao` | Latn | stress | 3 | rules | a word list with stress |
| Yao | `yao` | Latn | tone, vowel length (in part) | 3 | rules | a word list with tone |
| Yaouré | `yre` | Latn | tone | 3 | rules with tone |  |
| Yapese | `yap` | Latn | vowel quality, vowel length | 3 | rules | a word list with vowel quality and vowel length |
| Yaqui | `yaq` | Latn | pitch accent | 3 | rules | a word list with accent |
| Yareba | `yrb` | Latn | stress | 3 | rules | a word list with stress |
| Yatzachi Zapotec | `zav` | Latn | tone | 3 | rules | y in the table is doubtful |
| Yau | `yuw` | Latn | stress (not described) | 2 | rules | phonology of Yau itself |
| Yawa | `yva` | Latn | consonant quality (by rule) | 1 | rules | a word list to measure it |
| Ye'kwana | `mch` | Latn | vowel length (by rule) | 1 | rules with stress | the Brazilian spelling (ä ö) |
| Yeli Dnye | `yle` | Latn | nasality (by rule), stress (by rule) | 2 | rules with stress | number words |
| Yemba | `ybb` | Latn | tone | 3 | rules with tone |  |
| Yine | `pib` | Latn | nasality, unwritten vowels | 3 | rules with stress | a word list with nasal vowels |
| Yoloxóchitl Mixtec | `xty` | Latn | tone | 3 | rules with tone | a word list with tone |
| Yom | `pil` | Latn | tone | 3 | rules | a word list with tone |
| Yombe | `yom` | Latn | tone, vowel length, stress, vowel quality, consonant quality (by rule) | 3 | rules | a word list with tone, vowel length and vowel quality |
| Yongbei Zhuang | `zyb` | Latn | tone | 3 | rules with tone | the local reading of Wuming against the standard |
| Yopno | `yut` | Latn | stress (not described) | 2 | rules | a source for the stress |
| Yoruba | `yo` | Latn | tone (in part) | 1 | rules with tone | joined vowels; texts without tone marks |
| Yosondúa Mixtec | `mpm` | Latn | tone | 3 | rules with tone | a word list with tone |
| Yucatec Maya | `yua` | Latn | stress (by rule) | 2 | rules with stress and tone |  |
| Yucuna | `ycn` | Latn | vowel length, pitch accent | 3 | rules with stress | a word list with vowel length and accent |
| Yurakaré | `yuz` | Latn | stress (not described) | 2 | rules with stress | a source for the stress |
| Zacatepec Mixtec | `mza` | Latn | tone (in part) | 1 | rules with tone | a description of this town |
| Zacatlán-Ahuacatlán-Tepetzintla Nahuatl | `nhi` | Latn | vowel length | 3 | rules with stress | a word list with vowel length |
| Zaghawa | `zag` | Latn | tone, vowel quality (in part) | 3 | rules with tone | a word list with tone |
| Zaiwa | `atb` | Latn | tone | 3 | rules | a word list with tone |
| Zande | `zne` | Latn | tense vowels and tone in the spelling of Congo and South Sudan | 3 | rules with tone | a word list with tone |
| Zarma | `dje` | Latn | tone, vowel length (in part) | 3 | rules with tone | a word list with tone |
| Zazaki | `zza` | Latn | stress (by rule), consonant quality (by rule) | 2 | rules with stress | a word list per dialect |
| Zeelandic | `zea` | Latn | vowel length (in part), spelling not fixed (in part) | 2 | rules with stress | number words 11-19 and the tens |
| Zhuang | `za` | Latn | tone (by rule) | 1 | rules with tone | tone of new loans from Chinese; a table of the tone sandhi of the standard |
| Zia | `zia` | Latn | pitch accent, stress (not described), nasality | 3 | rules | a word list with accent and nasal vowels |
| Zinza | `zin` | Latn | tone | 3 | rules with tone | a word list with tone |
| Zou | `zom` | Latn | tone, vowel length | 3 | rules | a word list with tone and vowel length |
| Zulu | `zu` | Latn | tone, stress (by rule) | 3 | rules with stress | a word list with tone |
| Zuni | `zun` | Latn | nothing | 1 | rules with stress |  |
| Ömie | `aom` | Latn | stress (not described), glottal stop | 3 | rules | a word list with the glottal stop |

### Abjads (23)

| Language | Code | Script | Not shown by the spelling | Context | Read by | Largest gap |
|---|---|---|---|---|---|---|
| Arabic | `ar` | Arab | short vowels, long consonants, stress (by rule) | 3 | sentence model and rules | case endings; the vowels of the dialects |
| Aramaic (Jewish, pointed) | `arc` | Hebr | stress (by rule), unwritten vowels (by rule), short vowels (in part) | 2 | rules with stress | a stress rule per verb and noun type |
| Assyrian Neo-Aramaic | `aii` | Syrc | short vowels (in part), long consonants | 3 | rules with stress | an unpointed running text beside its pointed form |
| Balti | `bft` | Arab | short vowels (in part) | 3 | rules | a word list; number words 31 to 99 |
| Burushaski | `bsk` | Arab | short vowels (in part) | 3 | rules with tone | a word list |
| Classical Syriac | `syc` | Syrc | short vowels (in part), long consonants (in part), consonant quality (in part) | 2 | rules with stress | pointed word list |
| Dari | `prs` | Arab | short vowels, long consonants, stress (by rule) | 3 | sentence model, rules with stress | the ending -ē of "a, one" |
| Deccani | `dcc` | Arab | short vowels, long consonants, stress (by rule) | 3 | sentence model, rules with stress | readings of its own (the Urdu model is used) |
| Gawri | `gwc` | Arab | short vowels (in part), tone (in part) | 1 | rules with tone | a text with vowel signs |
| Kashmiri | `ks` | Arab, Deva | short vowels (in part) | 2 | rules with stress | a vowelled lexicon for bare text |
| Kohistani Shina | `plk` | Arab | short vowels (in part) | 3 | rules with tone | a word list |
| Malay (Arabic) | `ms-arab` | Arab | short vowels, vowel quality, stress (by rule) | 3 | rules into the spelling of `ms` | a longer list of words with their Latin spelling |
| Northern Hindko | `hno` | Arab | short vowels, long consonants | 3 | rules with tone | a word list with the short vowels and long consonants |
| Northern Pashto | `pbu` | Arab | short vowels, schwa, long consonants, stress | 3 | sentence model, rules with stress | a word list with the short vowels, ə and long consonants |
| Pashto | `ps` | Arab | short vowels, stress, vowel quality | 3 | sentence model, rules with stress | names and new words |
| Persian | `fa` | Arab | short vowels, long consonants, stress (by rule) | 3 | sentence model, rules with stress | single words without a sentence |
| Saraiki | `skr` | Arab | short vowels, long consonants, stress (by rule) | 3 | rules with stress and tone | a reading model as for Urdu |
| Shina (Gilgiti) | `scl` | Arab | short vowels (in part) | 3 | rules with tone | a word list |
| Sindhi | `snd` | Arab, Deva | short vowels, vowel quality | 3 | rules; word list | a word list with the short vowels and vowel quality |
| Southern Hindko | `hnd` | Arab | short vowels, long consonants | 3 | rules with tone | a word list with the short vowels and long consonants |
| Turoyo | `tru` | Syrc | short vowels (in part), vowel length | 3 | rules with stress | an unpointed text beside its pointed form |
| Urdu | `ur` | Arab | short vowels, long consonants, stress (by rule) | 3 | sentence model, rules with stress | names and new words |
| Western Punjabi | `pnb` | Arab | short vowels, long consonants, tone, consonant quality | 3 | rules with stress and tone; word list | a word list with the short vowels, long consonants and tone |

### Abugidas (134)

| Language | Code | Script | Not shown by the spelling | Context | Read by | Largest gap |
|---|---|---|---|---|---|---|
| Alaba | `alw` | Ethi | unwritten vowels (by rule), vowel length, long consonants, pitch accent | 3 | rules | a word list with length |
| Amharic | `am` | Ethi | long consonants, unwritten vowels (by rule) | 3 | rules with verb patterns | long consonants of nouns |
| Angika | `anp` | Deva | inherent vowel (by rule), vowel length | 3 | rules | a word list with vowel length |
| Assamese | `as` | Beng | inherent vowel (by rule), vowel quality (by rule) | 2 | rules with stress |  |
| Awadhi | `awa` | Deva | inherent vowel, vowel length | 3 | rules with stress | a word list with vowel length |
| Awngi | `awn` | Ethi | unwritten vowels (by rule), long consonants, tone | 3 | rules | a table of the orders; a text |
| Badaga | `bfq` | Knda | consonant quality | 3 | rules | a settled spelling |
| Bagheli | `bfy` | Deva | inherent vowel (by rule), vowel length | 3 | rules | a word list with vowel length |
| Balinese (Aksara Bali) | `ban-bali` | Bali | word limits, stress (by rule) | 2 | rules into the spelling of `ban` | word splitting for running aksara |
| Bantawa | `bap` | Deva | consonant quality, vowel length | 3 | rules | the Kirat Rai script |
| Bench | `bcq` | Ethi | unwritten vowels (by rule), tone | 3 | rules | a word list with tone |
| Bengali | `bn` | Beng | inherent vowel, vowel quality, stress (by rule) | 3 | vowel model, rules with stress | the inherent vowel as ɔ or o; æ or e |
| Bhadarwahi | `bhd` | Deva | schwa, vowel length | 3 | rules with stress | words with short e o inside |
| Bhattiyali | `bht` | Deva | schwa, tone (in part) | 3 | rules with stress | a word list with ə |
| Bhilali | `bhi` | Deva | schwa (in part), vowel length | 3 | rules with stress | a modern description |
| Bhili | `bhb` | Gujr | inherent vowel (by rule), consonant quality | 3 | rules | one spelling for the dialects |
| Bhojpuri | `bho` | Deva, Kthi | inherent vowel (by rule), stress | 3 | rules with stress | a source for the loss and shortening of vowels |
| Bishnupriya | `bpy` | Beng | inherent vowel (by rule), vowel quality | 3 | rules | a word list with vowel quality |
| Bisu | `bzi` | Thai | unwritten vowels (by rule) | 2 | rules with tone | a word list to measure it |
| Bodo | `brx` | Deva | tone, inherent vowel (by rule) | 3 | rules with stress | a word list with tone |
| Braj | `bra` | Deva | inherent vowel, vowel length | 3 | rules | a word list with vowel length |
| Buginese (Lontara) | `bug-bugi` | Bugi | final consonants, long consonants, stress (by rule) | 3 | rules into the spelling of `bug` | a word list with the full spelling |
| Burmese | `my` | Mymr | word limits, consonant quality, vowel quality (in part) | 3 | word list and syllable rules with tone | voicing inside compounds |
| Chakma | `ccp` | Cakm | tone | 3 | rules | what the aspirated and retroflex letters are in speech |
| Chhattisgarhi | `hne` | Deva | inherent vowel (by rule) | 2 | rules with stress | a source for the stress |
| Dangaura Tharu | `thl` | Deva | inherent vowel (by rule), consonant quality | 3 | rules | numbers 31-99 |
| Desia ¹ | `dso` | Orya | not known | 1 | rules |  |
| Dhivehi | `dv` | Thaa | stress (by rule) | 1 | rules with stress |  |
| Dogri | `doi` | Deva | inherent vowel (by rule), tone, consonant quality | 3 | rules with stress and tone | a word list with tone |
| Doteli | `dty` | Deva | inherent vowel (by rule) | 2 | rules | number words and sounds described for Doteli |
| Dzongkha | `dz` | Tibt | inherent vowel (by rule), tone (by rule), silent letters (by rule) | 2 | rules with tone | register of second syllables |
| Eastern Cham | `cjm` | Cham | nasality, consonant quality (by rule), tone | 3 | rules | a word list with nasal vowels and tone |
| Eastern Lawa | `lwl` | Thai | unwritten vowels (by rule) | 2 | rules with stress and tone | an official spelling |
| Eastern Tamang | `taj` | Deva | tone | 3 | rules | a word list with tone |
| Gamale Kham | `kgj` | Deva | inherent vowel (in part), vowel quality | 3 | rules | a list with ɛ; the vowel of the last letter |
| Gamit | `gbl` | Gujr | schwa | 3 | rules | a description of the sounds |
| Garhwali | `gbm` | Deva | inherent vowel (by rule), stress (by rule) | 2 | rules with stress | a letter table for Garhwali of its own |
| Ge'ez | `gez` | Ethi | unwritten vowels (by rule), long consonants, stress (in part) | 3 | rules with stress | a word list with long consonants |
| Gondi | `gon` | Deva, Telu, Gonm, Gong | vowel length, inherent vowel (by rule) | 3 | rules | a word list with vowel length |
| Gtaʔ | `gaq` | Orya | vowel quality | 3 | rules | a primer with the letter values |
| Gujarati | `gu` | Gujr | inherent vowel (by rule), vowel quality, stress (by rule) | 3 | rules with stress | open and closed e o by word |
| Gurung | `gvr` | Deva | inherent vowel (by rule), tone (in part) | 2 | rules | a rule for writers who mark every bare consonant |
| Halbi | `hlb` | Deva | inherent vowel (by rule) | 2 | rules with stress | a word list to measure it |
| Harauti | `hoj` | Deva | inherent vowel (in part) | 2 | rules with stress | a source for the stress |
| Haryanvi | `bgc` | Deva | inherent vowel (by rule), tone (in part) | 2 | rules | tone and breath measured |
| Hindi | `hi` | Deva | inherent vowel (by rule), stress (by rule) | 2 | rules with stress | the dropped vowel in compounds |
| Ho | `hoc` | Orya | vowel length, inherent vowel (by rule) | 3 | rules | the spelling in Warang Citi and in Devanagari |
| Intha | `int` | Mymr | schwa | 3 | rules with tone | a text; the reduced syllables; number words |
| Isan | `tts` | Thai | word limits, tone (in part) | 3 | rules with tone | short and rare learned words; where a word ends |
| Javanese (Aksara Jawa) | `jv-java` | Java | word limits, vowel quality (in part) | 3 | rules with stress; word list | word splitting for running aksara |
| Jumli | `jml` | Deva | inherent vowel, vowel length | 3 | rules | a rule for the vowel inside a word |
| Kachhi | `kfr` | Gujr | inherent vowel (by rule), consonant quality (in part) | 2 | rules | numbers from 11 |
| Kangri | `xnr` | Deva | inherent vowel (by rule), tone, consonant quality | 3 | rules with stress and tone | a word list with tone |
| Kannada | `kn` | Knda | stress (by rule) | 1 | rules with stress |  |
| Kannauji | `bjj` | Deva | inherent vowel (by rule), consonant quality | 3 | rules | a source for the stress |
| Kham (Western Parbate) | `kjl` | Deva | inherent vowel, vowel length (in part), tone | 3 | rules | a rule for the vowel of the last letter |
| Khamti | `kht` | Mymr | tone (in part) | 1 | rules with tone | number words in the script |
| Khandeshi | `khn` | Deva | inherent vowel (by rule), consonant quality | 3 | rules | numbers 31-99 |
| Kharia | `khr` | Deva | schwa | 3 | rules | a word list with ə |
| Khmer | `km` | Khmr | word limits, unwritten vowels, silent letters (in part) | 3 | lexicon and syllable rules | words outside the lexicon |
| Khmu | `kjg` | Thai | tone, glottal stop (by rule) | 3 | rules with stress | the Latin alphabet used in Laos |
| Khün | `kkh` | Lana | inherent vowel, word limits | 3 | rules with tone | a word list to measure it |
| Kochila Tharu | `thq` | Deva | inherent vowel (by rule) | 2 | rules | number words |
| Konda-Dora | `kfc` | Telu | consonant quality (by rule) | 1 | rules | a word list to measure it |
| Konkani | `kok` | Deva | inherent vowel (by rule), vowel quality, vowel length (in part) | 3 | rules with stress | open and closed e o by word |
| Koya | `kff` | Telu | vowel length | 3 | rules |  |
| Kumaoni | `kfy` | Deva | inherent vowel (by rule), vowel length (in part) | 2 | rules | a source for the stress |
| Kurtöp | `xkz` | Tibt | tone (by rule), silent letters (by rule) | 2 | rules with tone | a running text in Tibetan letters |
| Kurukh | `kru` | Deva | vowel length, inherent vowel (by rule), glottal stop | 3 | rules with stress | a word list with vowel length and the glottal stop |
| Kuvi | `kxv` | Orya | vowel length (in part), glottal stop | 3 | rules | a source that states the value of the dot |
| Kuy | `kdt` | Thai | tone, consonant quality (by rule), word limits | 3 | rules with stress | a word list with tone |
| Lao | `lo` | Laoo | word limits, tone (by rule) | 3 | word list and syllable rules with tone | where a word ends, never measured |
| Lepcha | `lep` | Lepc | consonant quality (by rule), stress (not described) | 2 | rules | a source for the stress |
| Limbu | `lif` | Limb | nothing | 1 | rules | number words over 10000 |
| Lü | `khb` | Talu | nothing | 1 | rules with tone | the Tai Tham spelling |
| Maale | `mdy` | Ethi | unwritten vowels (by rule), long consonants, tone | 3 | rules | a word list with length and tone |
| Magahi | `mag` | Deva, Kthi | inherent vowel (by rule) | 2 | rules with stress | a source for the stress |
| Mahasu Pahari | `bfz` | Deva | schwa, consonant quality (by rule) | 3 | rules with stress | words with ts dz |
| Maithili | `mai` | Deva | inherent vowel (by rule), vowel length (by rule), stress (by rule) | 2 | rules with stress | a source for the shortening of vowels |
| Malayalam | `ml` | Mlym | consonant quality (by rule), stress (by rule) | 1 | rules with stress | voice in loans |
| Malvi | `mup` | Deva | schwa, consonant quality (by rule) | 3 | rules with stress | a word list with ə |
| Marathi | `mr` | Deva | inherent vowel (by rule), consonant quality, stress (by rule) | 3 | rules with stress | ts dz against tʃ dʒ by word |
| Meitei | `mni` | Mtei | tone, stress (by rule) | 3 | rules with stress | a word list with tone |
| Mewari | `mtr` | Deva | inherent vowel (by rule), consonant quality | 3 | rules with stress | a source for the stress |
| Mon | `mnw` | Mymr | tone (by rule), vowel quality, inherent vowel (by rule), silent letters (by rule) | 3 | rules | a word list; the spelling is historical |
| Munda | `unx` | Orya | vowel length (in part) | 1 | rules | a source for the stress |
| Nepali | `ne` | Deva | inherent vowel, stress (by rule) | 3 | vowel model, rules with stress | verbs and nouns that end alike |
| Newar | `new` | Deva | stress (by rule) | 1 | rules with stress |  |
| Nimadi | `noe` | Deva | inherent vowel (by rule), consonant quality | 3 | rules with stress | a source for the stress |
| Northern Khmer | `kxm` | Thai | word limits, short vowels | 3 | rules | a word list with the short vowels |
| Northern Thai | `nod` | Lana | word limits, vowel length (in part) | 3 | rules with tone | learned words; where a word ends |
| Nyah Kur | `cbn` | Thai | nothing | 1 | rules with tone | a word for zero |
| Odia | `or` | Orya | nothing | 1 | rules with stress |  |
| Pa'O | `blk` | Mymr | nothing | 1 | rules with tone | a longer text to check |
| Palya Bareli | `bpx` | Deva | schwa (in part), vowel length | 3 | rules with stress | a description of the sounds |
| Patani Malay | `mfa` | Thai | consonant quality (by rule) | 2 | rules with stress | a longer text to check |
| Pengo | `peg` | Orya | vowel length | 3 | rules | a primer with the letter values |
| Powari | `pwr` | Deva | schwa, consonant quality (by rule) | 3 | rules with stress | व as b or ʋ |
| Punjabi | `pa` | Guru | tone (by rule), inherent vowel (by rule), stress (by rule) | 2 | rules with stress and tone | tone inside words |
| Pwo Karen | `pwo` | Mymr | word limits, consonant quality (in part) | 3 | rules with tone | a second list with sounds |
| Rajasthani | `raj` | Deva | inherent vowel (by rule), tone (in part) | 2 | rules with stress | a word list with the implosives |
| Rajbanshi | `rjs` | Deva | inherent vowel (by rule), stress (by rule) | 2 | rules with stress | numbers 31-99 |
| Rakhine | `rki` | Mymr | consonant quality, schwa | 3 | rules with tone | a word list with ə |
| Rana Tharu | `thr` | Deva | inherent vowel (by rule) | 2 | rules | numbers 31-99 |
| Rangpuri | `rkt` | Beng | inherent vowel (by rule), vowel quality (by rule) | 2 | rules | a source for the reading of the letters; number words |
| S'gaw Karen | `ksw` | Mymr | nothing | 1 | rules with tone | tones by dialect |
| Sadri | `sck` | Deva | inherent vowel (by rule) | 2 | rules | a phonology with word stress |
| Sanskrit | `sa` | Deva | stress (by rule) | 2 | rules with stress |  |
| Saurashtra | `saz` | Saur | nothing | 1 | rules | number words from 11 in the script |
| Sebat Bet Gurage | `sgw` | Ethi | unwritten vowels (by rule), long consonants | 2 | rules | a word list |
| Shan | `shn` | Mymr | nothing | 1 | rules with tone |  |
| Shekhawati | `swv` | Deva | inherent vowel (by rule), tone (in part), consonant quality | 3 | rules with stress | a word list with tone |
| Sherpa | `xsr` | Deva | tone, inherent vowel (by rule) | 3 | rules | a word list with tone |
| Shwe Palaung | `pll` | Mymr | word limits, unwritten vowels (in part) | 3 | rules with tone | word division |
| Silt'e | `stv` | Ethi | unwritten vowels (by rule), vowel length (in part), long consonants | 3 | rules | number words; a word list with length |
| Sinhala | `si` | Sinh | inherent vowel, stress (by rule) | 3 | vowel model, rules with stress | a or ə in rare words |
| Southeastern Kolami | `nit` | Telu | consonant quality (by rule) | 1 | rules | a source for the stress |
| Southern Thai | `sou` | Thai | word limits, tone (in part) | 3 | rules with tone | short and rare learned words; a word list to measure it |
| Sundanese (Aksara Sunda) | `su-sund` | Sund | stress (by rule) | 2 | rules into the spelling of `su` | as the Latin file |
| Sunuwar | `suz` | Deva | glottal stop, consonant quality | 3 | rules | standard spelling |
| Sylheti | `syl` | Sylo | tone, vowel quality | 3 | rules with stress and tone | a word list with tone and vowel quality |
| Tai Dam | `blt` | Tavt | nothing | 1 | rules with tone | a word for zero |
| Tamil | `ta` | Taml | consonant quality (by rule), stress (by rule) | 1 | rules with stress | voice in loans |
| Tavoyan | `tvn` | Mymr | consonant quality | 3 | rules with tone | a word list to measure it |
| Telugu | `te` | Telu | consonant quality (in part), stress (by rule) | 1 | rules with stress | which words have ts dz for c j |
| Thai | `th` | Thai | word limits, tone (by rule), unwritten vowels, vowel length (in part) | 3 | lexicon and syllable rules with tone | words with two readings; tones of English loans |
| Tibetan | `bo` | Tibt | inherent vowel (by rule), tone (by rule), word limits, silent letters (by rule) | 3 | rules with tone | where a word ends |
| Tigre | `tig` | Ethi | unwritten vowels (by rule), long consonants, stress (in part) | 3 | rules with stress | a word list with long consonants |
| Tigrinya | `ti` | Ethi | long consonants, unwritten vowels (by rule) | 3 | rules with verb patterns | long consonants of nouns |
| Tulu | `tcy` | Knda | vowel quality (in part), stress (not described) | 2 | rules | final e or ɛ of verbs |
| Urak Lawoi' | `urk` | Thai | unwritten vowels | 3 | rules with stress | a word for zero |
| Western Lawa | `lcp` | Thai | unwritten vowels | 3 | rules with stress and tone | a word list to measure it |
| Xamtanga | `xan` | Ethi | unwritten vowels (by rule), long consonants, stress | 3 | rules | a word list |
| Yamphu | `ybi` | Deva | nothing | 1 | rules | running text |

### Syllabaries (8)

| Language | Code | Script | Not shown by the spelling | Context | Read by | Largest gap |
|---|---|---|---|---|---|---|
| Cherokee | `chr` | Cher | vowel length, tone, glottal stop, consonant quality | 3 | rules | a word list with vowel length, tone and the glottal stop |
| Kunigami | `xug` | Kana | pitch accent, word signs | 3 | rules | number words; words written with characters |
| Miyako | `mvi` | Kana | pitch accent, word signs | 3 | rules | number words; words written with characters |
| Nuosu | `ii` | Yiii | nothing | 1 | rules with tone | number words |
| Okinawan | `ryu` | Kana | pitch accent, word signs | 3 | rules | the two accent classes; words written with characters |
| Vai | `vai` | Vaii | tone, vowel length, nasality (in part) | 3 | rules | a word list with tone and vowel length |
| Yaeyama | `rys` | Kana | pitch accent, word signs | 3 | rules | number words; words written with characters |
| Yonaguni | `yoi` | Kana | pitch accent, word signs | 3 | rules | number words; words written with characters |

### Characters (5)

| Language | Code | Script | Not shown by the spelling | Context | Read by | Largest gap |
|---|---|---|---|---|---|---|
| Cantonese | `yue` | Hani | word signs, word limits | 3 | lexicon and sentence model | changed tones outside the lexicon |
| Gan | `gan` | Hani | word signs, word limits | 3 | character table with the choice of the Mandarin reader | native function words; rare characters |
| Jin | `cjy` | Hani | word signs, word limits | 3 | character table with the choice of the Mandarin reader | native function words; rare characters |
| Mandarin | `zh` | Hani | word signs, tone (by rule), word limits | 3 | lexicon and reading rules | rare readings in names |
| Xiang | `hsn` | Hani | word signs, word limits | 3 | character table with the choice of the Mandarin reader | native function words; rare characters |

### Mixed (25)

| Language | Code | Script | Not shown by the spelling | Context | Read by | Largest gap |
|---|---|---|---|---|---|---|
| Ainu | `ain` | Latn, Kana, Cyrl | pitch accent (in part) | 2 | rules with stress | words with accent on an open first syllable |
| Carrier | `crx` | Latn, Cans | pitch accent, consonant quality (by rule) | 3 | rules | a word list with accent |
| Classic Maya | `emy` | Latn | vowel length, glottal stop | 3 | rules with stress | a word list with vowel length and the glottal stop |
| Dawro | `dwr` | Latn, Ethi | pitch accent, vowel length (in part), long consonants (in part) | 3 | rules | number words |
| Eteocypriot | `ecy` | Latn, Cprt | consonant quality (by rule), vowel length, stress (not described), unwritten vowels (by rule) | 3 | rules | the language is not understood |
| Gamo | `gmv` | Latn, Ethi | pitch accent, vowel length (in part), long consonants (in part) | 3 | rules | a word for zero |
| Gandhari | `pgd` | Latn, Khar | vowel length, long consonants, consonant quality (by rule) | 3 | rules | a rule for the weakened consonants |
| Gofa | `gof` | Latn, Ethi | pitch accent, vowel length (in part), long consonants (in part) | 3 | rules | a word for zero |
| Hanunoo | `hnn` | Latn, Hano | stress, consonant quality (in part) | 3 | rules with stress | a word list with stress |
| Hittite | `hit` | Latn, Xsux | word signs, stress (by rule) | 3 | rules with stress | word signs with their Hittite reading |
| Inuktitut | `iu` | Latn, Cans | stress (by rule) | 1 | rules with stress | number words |
| Japanese | `ja` | Jpan | word signs, pitch accent, word limits | 3 | dictionary and sentence model | readings of names; characters with two readings |
| Kafa | `kbr` | Latn, Ethi | tone, long consonants (in part) | 3 | rules | a word list with tone |
| Luwian | `xlu` | Latn | word signs, stress (by rule) | 3 | rules with stress | hieroglyph sign table |
| Maba | `mde` | Latn, Arab | tone, short vowels (in part) | 3 | rules | a text; a word list with tone |
| Mandailing | `btm` | Latn, Batk | stress (not described) | 2 | rules | a source for the stress |
| Mycenaean Greek | `gmy` | Latn, Linb | consonant quality, vowel length | 3 | rules | a word list with vowel length |
| Naskapi | `nsk` | Latn, Cans | vowel length (in part), consonant quality (by rule), stress | 3 | rules | a word list with stress |
| Ojibwe | `oj` | Latn, Cans | stress (by rule), vowel length (in part), long consonants (in part) | 2 | rules with stress | a list that pairs syllabics with the Latin spelling |
| Old Persian | `peo` | Latn, Xpeo | stress (by rule), short vowels (in part) | 2 | rules with stress | number words |
| Pali | `pli` | Latn, Deva | vowel length (by rule) | 1 | rules | Burmese, Thai, Sinhala, Khmer script |
| Palula | `phl` | Latn, Arab | short vowels (in part), pitch accent | 3 | rules with stress | a word list with accent |
| Plains Cree | `crk` | Latn, Cans | consonant quality (by rule), vowel length (in part) | 2 | rules with stress | length for unpointed syllabics (a word list) |
| Wolaytta | `wal` | Latn, Ethi | pitch accent, vowel length (in part), long consonants (in part) | 3 | rules | a word list with the accent |
| Yemsa | `jnj` | Latn, Ethi | tone (in part), vowel length (in part), long consonants (in part) | 2 | rules with tone | a table of the first and sixth order |
