# Old Irish (`sga`)

Rules in `data/rules/sga.rules`: normalised spelling of the 8th and 9th centuries. Slender consonants beside e i, `c p t` voiced and `b d g m` fricative after a vowel, unstressed vowels
ə or u. Stress on the first syllable, or after the dot of the verbs (`as·beir`).

**Score.** Reference: the English Wiktionary list (WikiPron `sga_latn_broad, sga_latn_narrow`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **71.8%** of 3010
words, 7.1% phone errors with the folds of `tools/collapse_sga.py`; 68.3% and 9.7% without them.

Sources: Wikipedia "Old Irish"; Wiktionary "Appendix:Old Irish pronunciation"; R. Thurneysen, "Handbuch des Alt-Irischen" (1909), § 148, 149, 237.

## Known gaps

* Numbers: the words are those of the Wiktionary entries, joined with `ar` as in their examples; from 200 on the joining is built by the same words. No word for 0: it is read in Irish (our choice).
* Verb prefixes without a dot are known only in a few shapes.
* `c p t` after l n r, and h between vowels (`doicc`), are not shown by the spelling.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **73.8%** of 709 words, 6.6% phone errors (without the folds of `tools/collapse_sga.py`: 70.5%).

## 2026-12-23

Development 71.8% → 74.6% (PER 7.1% → 6.3%); the third whose words were not looked at (its score was, when rules were chosen) 69.8% → 71.7%. The fold is unchanged. The test figure above was taken before these changes.

* Verb prefixes without the dot are known in more shapes: *do- ad- con-* before *r*, *do-* before *g ce me*, *ro-* before *c*, *fo-* before *ce cr* (*dorat* `d̪orad̪`, *dogníu* `d̪oɡʲnʲiːu`): the consonant after them is the one of a beginning.
* Between *do- fo-* and a vowel there is `h` (*doacair, foácaib*: 28 of 28 words); *du-* is the prefix *do-* (not in *dub*).
* *c* before *th* stays `k` (*pectha*); the ordinals in *-mad* have the weak `β̃`.

These are regularities of the development words; the appendix of Wiktionary names the unwritten `h`.

Eclipsed *b d g* at the beginning of a word (*mbó, ndé, nglas*) are the nasal and the stop, `mb n̪d̪ ŋɡ`, no longer the nasal alone. R. Thurneysen, "Handbuch des Alt-Irischen" (1909, on Wikisource, in German), § 237: a nasal is put
before *d b g*, where *t c p* are changed; § 148 and 149: *nd* before a vowel is always kept in the Würzburg glosses (8th century) except in unstressed words such as the article, *mb* probably likewise; the spelling `nn` for it
turns up only in the later Milan glosses. For later texts `m n` may therefore be right. Wikipedia "Old Irish" gives `m n ŋ`, after one web guide of 1998. The list has nasal and stop in 34 of 36 words.
Development 74.6% → **75.8%** (PER 6.3% → 6.0%), without the fold 71.1% → 72.3%; no word was lost.

* A verb with the dot and a last vowel pair has the stress there (*do·cói* `d̪okˈoːi`); an order error had put it on the first syllable. No development word has it.
