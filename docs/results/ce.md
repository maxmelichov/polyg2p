# Chechen (`ce`)

Rule file `data/rules/ce.rules`. Variety: the Lowland literary standard, Cyrillic (spelling of 1938 and of 2020).
**Status: indicative.** The spelling leaves out three things the listener needs, and rules cannot bring them back:

* vowel length: а is `a` or `aː`, и у э likewise. 118 of the 376 dev transcriptions have a long vowel. The file writes long
  vowels only where the spelling shows them (ий ув уьй);
* the diphthongs: о is `o` or `uo`, е is `e` or `ie`, оь is `ø` or `yø`. The file writes `uo ie` in the positions where they
  are the rule (end of the word, most words of one syllable for е, closed last syllables for о);
* nasal vowels: the -н of the genitive and the infinitive. Written as a nasal vowel at the end of longer words.

A word list with length marks would fix all three.

Consonants are complete: ejectives, geminates `tː`, `q qʼ ʁ ħ ʕ`, voiceless `r̥` (рхӏ). Stress is initial. The palochka may be
typed Ӏ ӏ I l i і 1 |.

Sources: Wikipedia "Chechen language" (after Nichols); numerals: Wiktionary, E. Chan's survey, the Intercontinental Dictionary Series (ids.clld.org, CC BY 4.0).

WikiPron `che_cyrl_broad`, split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 362 | 50.6% | 16.1% | 85.6% | 4.3% |
| **test** | 99 | **41.4%** | 15.6% | **79.8%** | 5.3% |

The lang score ignores vowel length (the editors also disagree on it: гӏала `ʁala`, `ʁaːla`) and the notation of `q ʕ x`, and it does not ask whether a long consonant is
written `tt` or `tː` (4 words; 84.5% without that line, 85.6% with it);
the broad score is the honest measure of what is lost.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
