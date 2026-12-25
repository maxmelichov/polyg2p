# Western Punjabi (`pnb`, Shahmukhi)

Rules in `data/rules/pnb.rules` on the common part in `hnd.rules`. Letters, vowel signs and tones as in Gurmukhi Punjabi (`pa`): voiced aspirates at the start of
a word are voiceless with the low tone `˩`, elsewhere plain with the high tone `˥` before them, as is a lost `ہ`. The infinitive ends in `ɳaː` (`naː` after ر ڑ ن).
A single consonant between a short vowel and a last long one is double (`کتا`), which the script does not show. So is a stop after a short vowel at the end of a word (`ہتھ ɦəttʰ`)
and, with s and m, before the ending of the infinitive (`رکھنا ɾəkkʰɳaː`). `-یا` after a consonant is `ɪjaː`, `-یاں` `iːjãː`; a last `و` behind a short vowel is `uː` (`لڈو`). ع after the first consonant lengthens the a (`وعدہ ʋaːdaː`).
Arabic and Persian words have the vowels of their shape, as in [hnd](hnd.md). The stress goes by weight: on a syllable with tone,
else the first with a long vowel and a consonant, else the penult. 6,267 words are listed with
the vowels of their Gurmukhi spelling (`کیتا kiːtaː`, `دتا dɪttaː`, `اپنا aːpɳaː`): pairs of the two spellings in the lexemes of Wikidata (CC0) and 450 frequent words in
`tools/pnb_readings.txt`, both by `tools/pnb_words.py`. In running text about 60% of the words are in it or were right without it. Where Shahmukhi writes two words alike the more frequent one is read (`توں` tõː "from", also tũː "you").

**Score.** WikiPron `pan_arab_broad` (CC BY-SA, evaluation only), development part, 860 words: 22.0% (17.4% before), 29.9% phone errors (32.8%); with the folds of `tools/collapse_pnb.py` (signs for tone,
weak last vowel) 34.9% (27.4%), 23.2% (26.9%), and with the rules of 2026-12-23 38.1%, 21.4%: 34.4% to 38.2% on the two thirds they were written on, 36.0% to 38.0% on the third that was not looked at. The fold was written on this same list. The test part was not scored.

Today, with ˩˥ taken for the high tone: **39.0%**, 20.7% (24.0%, 28.4% without the fold; 38.4% without the line for ˩˥). ˥˩ is not folded: the list has it for the low tone (`بھابی`) and for the high one (`پہاڑ`); with it the score would be 39.3%.
With the word list of 2026-12-25: **45.2%**, 18.4%.
Most of the gain of the fold is one line: a weak ə that the list writes after a last consonant (`زبان` zəbaːn, zəbaːnə̆) is not scored; without that line it is 29.1%, 24.1%. The length of a is not scored either (short a is no phoneme of its own; 38.3% without that line).

Sources: Q. Hussain et al., "Punjabi (Lyallpuri variety)", Journal of the IPA 50 (2020), doi 10.1017/S0025100319000021 (sounds, tones, stress); Wikipedia "Shahmukhi",
"Punjabi language"; English Wiktionary, number list for Western Punjabi.

## Known gaps

* In words that are not listed `ɪ` and `ʊ` are read `ə` (the most frequent error); `ی` and `و` between consonants are guessed (eː, oː); other doubling is read only when written.
* `ن` for ɳ is read ɳ in the infinitive and in the list only, `ل` for ɭ only in the list.
