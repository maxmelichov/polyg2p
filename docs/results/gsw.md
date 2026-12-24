# Swiss German (`gsw`)

Rules in `data/rules/gsw.rules`: the Dieth spelling with the sounds of Zurich German. Doubled vowels are long, `ie ue üe` iə uə yə, `ch` x, `k ck` kx, `pp tt gg` strong stops,
a grave accent gives the open vowel, `e` after the first syllable ə. Stress on the first syllable except in `ver- be- ge- er-`. Numbers: `drüezwänzg`.

**Score.** Reference: the English Wiktionary list (WikiPron `gsw_latn_broad`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **77.7%** of 354
words, 5.7% phone errors with the folds of `tools/collapse_gsw.py`; 49.7% and 15.2% without them.

Sources: German Wikipedia "Dieth-Schreibung"; Wikipedia "Zürich German", "Swiss German", "Help:IPA/Alemannic German"; Wikivoyage "Swiss German phrasebook" (numbers).

## Known gaps

* The spelling is free in practice; long vowels written with one letter are read short.
* Bern, Basel, Valais and Alsace differ (l as u, kh, no ü); their letters are read, with Zurich values (but see *k* in Alsatian below).
* `ei` is ei; for writers who follow Standard German it is æi.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **72.3%** of 94 words, 6.8% phone errors (without the folds of `tools/collapse_gsw.py`: 47.9%).

## 2026-12-23

Words with the letter *à*, which belongs to the Alsatian spelling (Orthal; French Wikipedia "Orthal"), have `k` for *k ck*: *slowàkisch* `sloʋɑkiʃ`, *Màrkt* `mɑrkt`, *Kuràsch* `kurɑʃ`, *Dànk* `dɑŋk`.
Alsatian has `k kʰ` and no `kx` (Wikipedia "Alsatian dialect", consonant table). Words without *à* keep the Zurich `kx`.

## st after a consonant (2026-12-23)

Alemannic Wikipedia "Züritüütsch" (Ortografii): *st, sp* are always *scht, schp*, also where the spelling keeps *st* in a compound. So *Bernstäi, Feststoff, Kunst* have `ʃt`. After a
vowel *st* stays, since the ending *-t* of verbs (*blaast*, H. J. Zingg, "Bärndütsch schrybe") and foreign words are written the same. Development words unchanged.

## Looked at again (2026-12-23)

The 48 wrong words of the seen part divide into: `ɔ` for *o* (7) and `ɛ ɛː` for *ä ää* (8) by other transcribers of the same letters, `z` for *s* (3), final *g* as `k` (2), single loans and names. No cause had a source or held over more than one
word family; nothing was changed.
