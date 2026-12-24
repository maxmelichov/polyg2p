# Scots (`sco`)

Rules in `data/rules/sco.rules` for the literary spelling, old and new kind (`guid`, `hoose`, `nicht`, `-ie`). Central values where dialects differ (`guid` ɡɪd,
`puir` peːr, `law` lɔː), length after the Scottish Vowel Length Rule, silent d t in `-nd -ld -ct`. Numbers as in `fower hunder an fowerty fower`. Stress: the
root, mostly the first syllable, not on `a- be- de- re- pre- pro- for- the-`, before `-tion`.

**Score.** Reference: Wiktionary (WikiPron `sco_latn_broad`, evaluation only), development part, 673 words: **69.2%** of the words, 9.7% phone errors with the
folds of `tools/collapse_sco.py` (dialect values of a, aw, ui; length; ç / x); 47.1% and 17.3% without them. The rules were written looking at this part.

-ei at the end is `aɪ` (threi, the Southern spelling); the second part of `aff-`, `up-` (`uphaud` ʌphɔːd, not `upper`) and of the pronouns in `-sel`, `-sels` keeps its vowel.

Sources: Wikipedia "Southern Scots", "Modern Scots", "Phonological history of Scots"; scots-online.org "Numbers", "Pronunciation" (word stress); C. Young, "Scots Learners' Grammar".

## Known gaps

* No standard spelling; `ea ei ai` before some consonants, s / z and θ / ð inside words are guesses. Romance words can have the wrong stress.
* Words with English spelling are read by the Scots rules. Hyphenated words are read as one word. No word for %.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **60.4%** of 192 words, 13.8% phone errors (without the folds of `tools/collapse_sco.py`: 36.5%).

## Sources in Scots (2026-12-23)

The Spelling Guide of the Online Scots Dictionary (scots-online.org) and Scots Wikipedia "Scots leid" give: *dule, bure, hure* `u`; *ay* "yes" `əi`; *mind, kind* with the vowel
of *wynd*, not of *find*; *t* silent after *ch* and *s* before *-en, -le* (*fochten, listen, thristle*); D. Purves, "The Spelling of Scots", has the same `ou` sound in *dule, bure, snuve*.
*y* before *-in* is the `i` of *cairy* (*cairyin*). *eneuch*, *allou* have the stress on the second syllable. Development words: 69.2% -> 69.5%, PER 9.7% -> 9.5%.

## Stress and endings (2026-12-23)

Development words 69.5% -> **72.2%**, PER 9.5% -> 8.6% (unseen third 68.3% -> 68.8%, so most of the gain is on the words that were looked at). A third of the development words was kept unseen while the rules were changed; the test part was not scored again.

* *-ld* keeps its *d* (*cauld, eild*: 5 of 7 seen words); *-nae* of the verbs is `nɪ`; the second syllable has the stress in *acc- acq- aff- adm-* before a heavy syllable (*affect, acquant*; not *affin*)
  and in *a-* + consonant + long vowel (*abeelity*); *y* before *ea* is `j`.
* Left: `a` or `ə` in the first syllable, `ɔ` or `o` before *r*, English readings of English spellings.

* *-tive, -sive* after another syllable have a short `ɪ` (*active, effective*), as the other vowels without stress. No development word has it.
