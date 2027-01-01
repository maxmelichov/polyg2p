# Arabic and its varieties

Arabic is written without most of its vowels, so polyg2p reads it in two steps:

1. A small character model restores the vowel marks (fatha, kasra, damma, sukun, tanwin) and shadda. Marks the writer already wrote are kept, but for a few closed-class words read from a table.
2. Rules (`src/ar.rs`) turn the vowelled text into IPA: the article and sun letters, hamza, the long-vowel letters, tāʾ marbūṭa, gemination, stress, and the sound changes of each variety.

**In the package:** the model for Modern Standard Arabic (`ar-msa.g2p`, 5.1 MB). It vowels the dialect codes too. The consonants, the article, the numbers and the closed-class words of a dialect are then its own, and its
other vowels are those of the standard language, changed by rules.

**Optional, not in the package:** `ar-dialect.g2p`, a model for the dialects, and `ar-lex.tsv`, the consonants of single dialect words. Both are share-alike (CC BY-SA 4.0). Examples marked **[pack]** need them.

Without any model the rules still run, but on bare text they can only read the consonants and long vowels, so the output is poor (10.1% of the words of Wiktionary right).

## Codes

A generic code (in italics) stands for its region. The ISO 639-3 codes in brackets are aliases.

| Region | Code | Variety | ق | ث ذ ظ | ض | ج | -a / -e | article |
|---|---|---|---|---|---|---|---|---|
| MSA | `ar` (`arb`) | Modern Standard Arabic (no case endings; see Final vowels) | q | θ ð ðˤ | dˤ | dʒ | a | al- |
| Levant | *`ar-lev`* (`apc`) | Levantine, generic | ʔ | θ ð ðˤ | dˤ | ʒ | e | il- |
| | `ar-lb` | Lebanese | ʔ | s z zˤ; list: t d dˤ | dˤ | ʒ | e | il- |
| | `ar-sy` | Syrian | ʔ | s z zˤ; list: t d dˤ | dˤ | ʒ | e | il- |
| | `ar-jo` (`ajp`) | Jordanian | ʔ | θ ð ðˤ | dˤ | dʒ | a | il- |
| | `ar-ps` | Palestinian, urban | ʔ | θ ð ðˤ (ktīr, aktar, mitl: t) | dˤ | ʒ | e | il- |
| | `ar-ps-rural` | Palestinian, rural | k | θ ð ðˤ | dˤ | dʒ | a | il- |
| Egypt | `ar-eg` (`arz`) | Egyptian (Cairo) | ʔ | list | dˤ | g | a | il- |
| | `ar-said` (`aec`) | Upper Egyptian (Ṣaʿīdi) | g | list | dˤ | dʒ | a | il- |
| Gulf | *`ar-gulf`* (`afb`) | Gulf, generic (Kuwait, Qatar, the Emirates) | g | θ ð ðˤ | ðˤ | dʒ (list: j) | a | il- |
| | `ar-najd` (`ars`) | Najdi | g | θ ð ðˤ | ðˤ | dʒ | a | al- |
| | `ar-hijz` (`acw`) | Hijazi | g | list (hāda, hādi: d) | dˤ | dʒ | a | al- |
| | `ar-bh` (`abv`) | Bahraini | g | θ ð ðˤ | ðˤ | dʒ (list: j) | a | il- |
| | `ar-om` (`acx`) | Omani (Muscat) | q | θ ð ðˤ | ðˤ | g | a | il- |
| | `ar-bdw` (`avl`) | Bedouin | g | θ ð ðˤ | ðˤ | dʒ | a | al- |
| Iraq | *`ar-iq`* (`acm`) | Iraqi (Baghdad) | g | θ ð ðˤ | ðˤ | dʒ | a | il- |
| Yemen | *`ar-ye`* (`ayy`) | Yemeni (Sanaa) | g | θ ð ðˤ | ðˤ | dʒ | a | al- |
| Sudan | *`ar-sd`* (`apd`) | Sudanese (Khartoum) | g | list | dˤ | dʒ | a | al- |
| Maghreb | `ar-ma` (`ary`) | Moroccan | q (list: g) | t d dˤ | dˤ | ʒ | a | l- |
| | `ar-dz` (`arq`) | Algerian (Algiers) | q (list: g) | t d dˤ | dˤ | dʒ | a | l- |
| | `ar-tn` (`aeb`) | Tunisian | q (list: g) | θ ð ðˤ | ðˤ | ʒ | a | l- |
| | `ar-ly` (`ayl`) | Libyan (Tripoli) | g | θ ð ðˤ (list: t d dˤ) | dˤ | ʒ | a | l- |

Where usage is mixed, the consonant of the standard language is the default and short word lists override it ("list" in the table): formal and religious words keep q (qānūn, iqtiṣād), inherited everyday words have t d dˤ in Egypt, the Hijaz,
Sudan, Damascus and Beirut (tlāta, ktīr, dahab) and every other word s z zˤ, the Gulf has j for ج in some words (diyāy, masyid), the Maghreb g for ق (gāl, bagra), Iraq tʃ for ك (tʃalb, simatʃ).

Where the column says e, tāʾ marbūṭa is still -a after emphatics, gutturals and r; elsewhere it is -a after every consonant.

### Towns and communities

These codes are read with the vowels of their parent and consonants of their own. They give the traditional dialect of the place, which public speech from the same place often is not. Endings that belong to a place
(the Gulf's feminine -itʃ, Mosul's -tu) are not modelled.

| Code | Parent | Variety | What differs from the parent |
|---|---|---|---|
| `ar-kw` | `ar-gulf` | Kuwaiti | g for ق, dʒ in the old words: tˤiriːdʒ, sˤidiːdʒ); tʃ in the old k words: tʃalb, simatʃ, tʃibiːr); j in a list of words; ðˤ for ض |
| `ar-ae` | `ar-gulf` | Emirati | as Kuwaiti, with j for every ج |
| `ar-qa` | `ar-gulf` | Qatari | g for ق, j in a list of words |
| `ar-sa-south` | `ar-gulf` | south-western Saudi | g; θ ð ðˤ kept, ðˤ for ض; j in a list of words, as the parent |
| `ar-om-bdw` | `ar-gulf` | Bedouin Omani (the interior) | g, j for ج, θ ð ðˤ kept |
| `ar-bh-baharna` | `ar-bh` | Baḥārna villages | f for ث, d for ذ, dˤ for ظ ض; dʒ; tʃ in the old k words |
| `ar-hijz-bdw` | `ar-najd` | Bedouin Hijazi | g, θ ð ðˤ kept, ðˤ for ض |
| `ar-bdw-pen` | `ar-najd` | Bedouin of the peninsula | alias |
| `ar-jo-bdw` | `ar-jo` | Bedouin Jordanian | g, tʃ in the old k words, θ ð ðˤ kept, ðˤ for ض |
| `ar-ps-bdw` | `ar-bdw` | Negev Bedouin | g; the article al-, the number words and the month names are the peninsula's, not those of Palestine |
| `ar-iq-mosul` | `ar-iq` | Mosul and the other qeltu towns | q and k kept, ɣ for ر |
| `ar-iq-south` | `ar-iq` | rural southern Iraq | g, dʒ in the old words; tʃ in the old k words; j in a list of words |
| `ar-sy-aleppo` | `ar-sy` | Aleppo | dʒ for ج |
| `ar-eg-alex` | `ar-eg` | Alexandria | alias |
| `ar-dz-const` | `ar-dz` | Constantine | q, dʒ, θ ð ðˤ kept, ðˤ for ض |
| `ar-dz-oran` | `ar-dz` | Oran | g, ʒ, t d dˤ |
| `ar-dz-rural` | `ar-dz` | rural Algerian | g, ʒ, θ ð ðˤ kept, ðˤ for ض |
| `ar-ly-benghazi` | `ar-ly` | Benghazi and the east | θ ð ðˤ kept, ðˤ for ض |
| `ar-ma-hilali` | `ar-ma` | Hilali Moroccan | alias |
| `ar-mr` | `ar-ma` | Hassaniya | **vowels wrong**: g, θ ð ðˤ kept, ðˤ for ض are Hassaniya's; the vowels and the number words are Moroccan, while Hassaniya keeps short vowels. Not for use where the vowels matter |
| `ar-tn-sahel`, `ar-tn-sfax` | `ar-tn` | the Sahel, Sfax | alias |
| `ar-ye-hadr` | `ar-ye` | Ḥaḍramawt | g, j for ج |
| `ar-ye-taiz` | `ar-ye` | Taʿizz and the south-west | q, g for ج, t d dˤ; ē ō for ay aw |

### Registers

A dialect code can carry a register:

| Code | Register | ق ث ذ ظ ض ك |
|---|---|---|
| `ar-hijz`, `ar-hijz-x-observed` | observed (default) | educated spoken Arabic: the word list and the model of the pack where present, then the built-in word lists and the variety's default |
| `ar-hijz-x-casual` | casual | the variety's own consonant in every word; q stays in a few fixed words (القرآن, القاهرة, قطر, العراق) and, where ق is ʔ or k, in learned words |
| `ar-hijz-x-formal` | formal | the standard consonants q θ ð ðˤ dˤ k in every word |

Vowels, tāʾ marbūṭa and ج do not change with the register, and `ar` has none. `G2p::phonemize_code` and the command line read the codes of towns and registers (also together: `ar-kw-x-casual`); `Lang::parse` does not know them.

### Latin script (Arabizi)

`ar-eg-Latn`, `ar-Latn-LB`, `ar-lev-Latn` and so on read chat spelling: 2 3 5 6 7 8 9 as letters inside a word, sh kh gh th dh,
el- as the article. Vowel length is read only where it is written double (ktiir, not ktir). It has not been scored.

## Endings, article, construct state

- The standard language is read without case and mood endings, as speakers do outside formal recitation; there is no option for them. Final vowels that belong to the word stay inside a phrase
  (ðahaba l-walad, ħajθu, ʔinna) and go before a pause. One word on its own is a citation form (kataba, kitaːb).
- After a vowel the article has no vowel of its own and the long vowel before it is short (fi l-bajt, ʔila l-madrasa).
- Tāʾ marbūṭa is t before a noun that it belongs to (dʒaːmiʕat al-qaːhira) and h before a pause after a long vowel (ħajaːh). An indefinite second noun (ħaːlat wafaːt) is left without t.

## Numbers

Numbers are read as the words of the region, also written with Arabic-Indic digits (٢٥): cardinals up to 10¹⁸, decimals, percent, dates (day before month) with the month names of the region, Hijri years, clock
times, ranges, fractions, money with its hundredths, units, and abbreviations such as د. and ق.م. In the standard language 3 to 19 agree with the counted noun, hundreds and thousands take the construct form, and hours, days and centuries are
ordinals. Telephone numbers go digit by digit.

## Accuracy

All sets were also used while the rules were written, so none is a held-out test, unless the row says so.

With the model of the package:

| Set | n | Measure | polyg2p | espeak-ng |
|---|---|---|---|---|
| Wiktionary (WikiPron), standard Arabic, single words | 14,272 | words right | 78.4% | 42.4% |
| the same, weighted by frequency | 14,272 | words right | 96.0% | 73.7% |
| Arabic Speech Corpus, bare text, kept apart and scored once | 382 | phone error rate (its case endings count) | 21.4% | |
| the same with the vowels written | 382 | phone error rate | 1.21% | |
| WikiNews, vowel marks that change the reading | 400 | marks / words wrong | 4.1% / 11.6% | |
| SHAMS, Levantine speech | 278 | characters wrong | 18.4% | |
| Wiktionary, Palestinian / Egyptian / Hijazi / Moroccan single words | 2,513 / 590 / 1,891 / 1,833 | words right | 42.9% / 44.4% / 54.8% / 37.4% | |

With the optional pack:

| Set | Measure | Score |
|---|---|---|
| WikiNews, standard Arabic | marks wrong, without case endings | 3.36% |
| SHAMS, Levantine speech | characters wrong | 11.85% |
| QCRI DialG2P, Egyptian / Levantine | phone error rate | 3.80% / 5.66% |
| Wiktionary single words: Egyptian / Moroccan / Hijazi / Gulf | phone error rate | 11.0% / 15.1% / 12.3% / 16.0% |
| Wiktionary single words: South Levantine / North Levantine / Tunisian | phone error rate | 12.2% / 19.1% / 21.2% |

Oman, Yemen, Sudan, Algeria, Libya and Najd have only been compared with sentences that a language model wrote; no speaker has checked them.

Speed: about 480 sentences per second on one core with the model of the package, 26 to 29 ms per sentence with the pack.

## Limits

- Latin-script words in Arabic text are read by the English engine, which needs `en.lex` and `en.g2p` in the same data directory; without them every Latin word is spelled letter by letter.
- The past tense in -t is one spelling for "I did", "you did" and "she did" (عملت): the model chooses from the sentence, and after a feminine subject it still often reads the first person.
- A single word is harder than a sentence: أبرز can be a perfect (abraz) or an imperative (abriz), علم ʕallam or ʕilim. Homographs the context does not settle are read with the commoner vowels.
- The package gives the dialects the vowels of the standard language. In the Levant, Egypt, Iraq and the Gulf a table corrects the commonest words (هون, مين, بدك).
- `ar-mr` (Hassaniya) has the consonants of the dialect and wrong vowels: they are Moroccan, while Hassaniya keeps short vowels.
- The model of the package is weaker on classical text than on modern text.
- Number words: for 11 to 19 in Iraq the Gulf words are said, for the hundreds of Algeria those of Morocco, and for Libya the Levantine words; the hundreds of Sudan and Yemen are not confirmed. A date with both parts up to 12 is read day first.
- Loans: و ي are often ō ē there (balkōn), and the model reads them as in native words.
- Not modelled: Najdi affrication, the finer vowel loss of the Maghreb, a helping vowel between words (bint kbīre → binit kbīre), and the Egyptian assimilation of the article to ج ك.

Licences and attributions of the files: `licenses/NOTICE`. What some tables rest on: [data files](data-files.md#facts-taken-from-other-sources).
