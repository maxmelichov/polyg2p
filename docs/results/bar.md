# Bavarian (`bar`)

Rules in `data/rules/bar.rules`: Central Bavarian. There is no standard spelling; the letters are read as the Boarische Umschrift of the Bavarian Wikipedia explains them.
`å` ɔ, `a à` a, `ia ua oa ea` with ɐ̯, `ei` aɪ̯, `-er -a` ɐ, `p t` as `b d`, `k` before l r n as ɡ, long vowels before one consonant letter, syllabic l n.

**Score.** Scored on the development part (words with sha256 % 5 != 0) of WikiPron `bar_latn_broad` (English Wiktionary, CC BY-SA, evaluation only). 1096 words: **74.8%** with the folds of `tools/collapse_bar.py`, 6.7% phone errors; 14.8% without them, because
the gold writes the voiceless lenes with a ring and several towns side by side.

Sources: Bavarian Wikipedia "Boarische Umschrift"; German Wikipedia "Bairisch"; English Wikipedia "Bavarian language", "Viennese German", "Standard German phonology".

## Known gaps

* Words written with `a` or `o` for å (Wassa, Voda) are read with the letter that stands there; vowel length is right only where the spelling follows the one-consonant rule.
* The sources state no stress for Bavarian: the first syllable, or the second after be- ge- ver-, as in Standard German. Loans and place names can be wrong.
* No joining word in 101 to 199; Million, Komma and null are the Standard German words.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **70.8%** of 284 words, 8.3% phone errors (without the folds of `tools/collapse_bar.py`: 12.7%).

## b between vowels (2026-12-23)

*b* between vowels and before the *l r* of the next syllable is `β`, the open variant that is the normal case (R. Schikowski, "Die Phonologie des Westmittelbairischen", LMU
München 2009, 3.1: *aber*); *w* is a different sound there. The word list has a stop in 12 such rows and `β ʋ v` in 17. Development words: 74.8%, unchanged, PER 6.7%.

## Prefixes and loans (2026-12-23)

Development words 74.8% -> **76.5%**, PER 6.7% -> 6.3% (unseen third 75.8% -> 76.1%). A third of the development words was kept unseen while the rules were changed; the test part was not scored again.

* *der-* is `dɐ` like *ver-*; *da-* and *zu-* of the adverbs are short and unstressed (*daham, dawei, zuwe*); short first vowel before *-ier* (*Panier*); *tsp chsp* have `ʃ` (*Hauptspeis*); *-oahr, -oih* have no second
  vowel; *t* stays in *ntr* (*hintre*); *í ú ñ* of names are read.
* Left: vowel length. Without it 85% are right; the entries disagree on the same word shape (*watschn* long, *Pitschn* short).
