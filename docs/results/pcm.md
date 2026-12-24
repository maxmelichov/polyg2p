# Nigerian Pidgin (`pcm`)

Rules in `data/rules/pcm.rules`, the Standard Naijá Orthography (28 letters), with `ẹ ọ` of its phonological form. `ch j sh zh` tʃ dʒ ʃ ʒ, `kp gb`, `ny` ɲ; a written acute is ˥. No stress mark.

**Score.** Not measured: no public word list or text with transcriptions was found. What stands below was checked against sources and by reading, by us;
**no speaker of Pidgin has checked it yet.**

## English spelling

Ordinary texts mix the Naijá spelling with English spelling inside one sentence: 62% of the words of the Declaration of Human Rights (3 321 words) and
40% of 29 pages of the Pidgin Wikipedia (10 094 words) are spelled as in an English word list. The choice is made per word (`english = en-gb`,
see [rule files](../rule-files.md)), in this order:

1. The word is **listed in the file**: read as listed. Function words (*di, dey* de, *wey* wɛ, *say* se, *make* mek, *don*), and Pidgin words and Nigerian places that look like another English word (*tek, wan, bi, stet, Lagos*).
2. The word has a letter that English has not (*ẹ ọ*, a tone mark) or is one letter long: read by the letters.
3. The word is **in the English dictionary** (`en.lex`): British English, then the sounds of `[english]` (*people* pipul, *right* rait, *school* skul, *society* sɔsajɛti).
4. All others, Naijá spellings and names (*wetin, pikin, una, abeg, sabi*): by the letters. An English word the dictionary does not have is read so too, and without `en.lex` in the data directory all words of 3 are.

An unstressed ə takes the sound of its letters, as Pidgin writers spell it: *national* naʃɔnal, *pixel* piksɛl; final *-er -ar* a, *-en -le* un ul.

| | before | now |
|---|---|---|
| CLDR: 275 English words beside their Pidgin names, looked at while the rules were written: read alike | 16% | 57% |
| CLDR: 140 more, not looked at | 21% | 64% |
| the same 140, phones that differ | 33% | 10% |
| word forms of Faraclas (56) | 9 | 53 |
| Guide: 172 English words, read as their Naijá spelling is read (e = ɛ, o = ɔ) | 36 | 152 |
| Wikipedia: 250 English words, read as one of the Pidgin spellings of the same pages (e = ɛ, o = ɔ) | 28 | 166 |

**None of this is a test on transcribed speech.** The CLDR rows compare with a spelling: the names of languages, countries, units and calendar words that the Pidgin
CLDR 50 writes with *ẹ ọ*, read by the rules of this file; a pair counts when its consonants are nearly the same. Of the pairs that still differ many differ in the
word (*units* and *yunit*) or in CLDR itself (*fes, sach, dizat* for one English vowel). The words of the last three rows are the sources of the rules.
A test needs some 200 words of such a text transcribed by a speaker.

Read by eye: the 230 most frequent words of 50 other pages of the Pidgin Wikipedia (17 057 words, 2026-12-24). There 26% of the words are listed, 33% read as English and
41% by the letters; 42% are read otherwise than before.

Sources: Ofulue and Esizimetor, Guide to Standard Naijá Orthography (ifra-nigeria.org); APiCS Online, "Nigerian Pidgin" (Faraclas); Unicode CLDR 50, `pcm`; numbers: Wikivoyage phrasebook. The source of each sound is beside its rule.

## Our own judgement

These have no source that says so; a speaker should confirm or correct them.

* The step from the words of the sources to every English word with the same sound, and the order of the four steps above.
* *we* is wi, the pronoun: 34 of 39 places in the texts above. In the Naijá spelling *we* is the relative word wɛ, which is then read wrongly.
* The words of the list that look English (*stet, muzik, tek, wan*) were picked from the texts; others are missing (*Musa, Tunde* are read as English names).
* *ur or our* ɔ (*church* ʧɔʧ, *work* wɔk) and *er ir ear* ɛ (*first* fɛst): the sources have words for both, and some against it (*sach, dizat*).
* Unstressed *o* is ɔ after CLDR (*galọn, sẹkọn*); Faraclas has o in some words (*se̱kond*).
* Clusters at the end of a word stay (*best, different*), except in words a source has without (*must, want, and*); speakers often leave the last consonant out.
* The final *-s* after a vowel is z, *e-* in *election* i (writers have *eleshon*), *-age* edʒ after the Guide (Faraclas *manij*), ʊə ɔ.

## Known gaps

* The Naijá spelling writes e for e and ɛ, o for o and ɔ; ɛ ɔ are given only in some 40 frequent words, so *moni* is moni and *money* mɔni. Tone is written only where the text has a mark.
* The word between hundreds and tens, and `ziro`, have no source.

## Related languages

The same count was made for the other English-based languages with a rule file (2026-12-23). In Jamaican, Krio, Bislama, Tok Pisin, Pijin, Belizean, Ndyuka,
Torres Strait Creole and Kriol 12 to 36% of the words are in the English word list, but the frequent ones are words of the language (*we, wan, save, mas,
gen*), and those in English spelling are mostly names and quotations: `english = ` would do harm and is not set. Tried on the Jamaican word list (development part, 307 words):
213 right with it, 223 without. Cameroon Pidgin (`wes`) is printed in English spelling too and has no rule file: the same way would fit, but the list of its own words needs a text of it, and none was at hand.
