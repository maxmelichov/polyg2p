# Sindhi (`snd`)

Rules in `data/rules/snd.rules`: the Arabic script of 52 letters and, in the same file, the Devanagari spelling of India. Implosives,
aspirates, ʂ, nasal vowels from ن.
**The short vowels are a guess.** The Arabic script leaves out ə ɪ ʊ and does not tell iː from eː or oː from uː. The file puts ə where two
consonants need a vowel, nothing at the end of a word (but ʊ in the infinitive), iː for ي and oː for و; about 860 words are listed, 560 of them with the vowels that their Devanagari or vowelled spelling has in Wikidata (CC0). Written
marks are read, and Devanagari has all vowels.

`جي` is `ʤeː`, the form of all oblique masculines and before `اندر`, `باري ۾` (only the feminine is jī); `ملڪ mʊlkʊ`, `هجڻ hʊʤəɳʊ`, `ڪڏهن kəɗəhɪ̃`, `جيڪڏهن`,
`اهي ɪheː` are in the word list (E. Trumpp, Grammar of the Sindhi Language, 1872: jēkaḍehē, huje, nouns in -u; Wikipedia "Sindhi language").

**Score.** Reference: WikiPron `snd_arab_narrow` and `snd_arab_broad` (CC BY-SA, evaluation only). Development part, 472 words,
with the folds of `tools/collapse_snd.py` (notation, final short vowel): **60.0%**, 13.0% phone errors (58.5%, 13.6% before the rules for Arabic words). With the word list of 2026-12-25 **63.8%**, 12.0%. Most errors are ə for ɪ or ʊ.

Arabic words have their vowels from their shape: `شاعر عالم` -ɪ-, `مشهور` -uː-, `انتظام استعمال` ɪ-ɪ-, `مستقبل` mʊsta-ɪ-, `مطالعو` mʊ-, -ɪstaːn, and no vowel in the last cluster of `لفظ فرش گوشت`. The two thirds of the words the rules
were written on went from 57.1% to 59.4%; the third that was not looked at stays at 61.1% (11.6% to 11.5% phone errors), as few such words are in it. In running text (137 000 words of Wikipedia) 1.6% of the words change.

Sources: Wikipedia "Sindhi language", "Sindhi transliteration"; r12a.github.io Sindhi orthography notes; E. Chan and UniNum (numerals); CLDR.

Some forms of "to be" and "to do" (`هئا hʊaː`, `هوندو huːndoː`, `ڪيو kəjoː`) come from the vowelled lexemes of Wikidata (CC0). `ڪيو` is
there as ڪَيو twice and ڪِيو once, `منهن` as مُنهِن (so too in منهن جو) and مُنهُن: the file has kəjoː and mũhɪ̃. `ڪئي` (ڪِئِي there, against ڪَيا ڪَيو; also "several") is left to the rules.

**A vowelled source for a reading model** (searched 2026-12-23): Wikidata has the vowel signs and the Devanagari spelling for about 700 written forms of 258 lexemes
(CC0), which is reliable but small. The mined part of Aksharantar (AI4Bharat, CC0; 37 000 words with a roman spelling) agrees with Wikidata in only 38 of the 72
places where Wikidata writes a short vowel (81 shared words). A model trained on both, stopped after 25 of 40 rounds when it no longer improved and tried without a list of
frequent words, scored below the rules (50.8% against 58.5%) and is not used. The Dakshina part is CC BY-SA.

The infinitive ends in `ʊ`, which the script leaves out (`ڪرڻ kərəɳʊ`, `هلائڻ həlaːɪɳʊ`): Tokyo University of Foreign Studies, Sindhi grammar, 11.1 ("-aṇu or -iṇu",
aa.tufs.ac.jp/~kmach/html/aa_sindhi/text_1/11_doushi_2.pdf). A noun in `əɳ` is read the same way. Development part: 32.2% -> 33.5%, phone errors 25.1% -> 23.8%; with the
folds, which drop the final vowel, 58.5%, 13.6% as before. The other final vowels are ʊ in masculines and ə or ɪ in feminines (journal of the Sindhi Language Authority,
journal.sindhila.org/sindhi/download.php?article=56, in Sindhi), so they need the gender of the word and are still not written.

Known gaps: no reading model for the vowels (as Urdu has); no stress; ان ين ون at the end are nasal only by rule; numbers 21 to 99
have the spelling of UniNum with the vowels of the words around them; the decimal word is not from a source.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **63.4%** of 112 words, 13.0% phone errors (without the folds of `tools/collapse_snd.py`: 34.8%).
