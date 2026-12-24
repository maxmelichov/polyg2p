# Mon (`mnw`)

Rules in `data/rules/mnw.rules`: the first consonant decides the register, clear or breathy (`̤`), and the register the value of every vowel sign; bare consonants before another are presyllables with ə; stacked consonants, subscripts and finals are read.

**Score.** WikiPron `mnw_mymr_broad`, development part (668 words, evaluation only): **40.4%** of words and 30.4% phone errors as written; **64.2%** and 17.3% with
`tools/collapse_mnw.py`. The list mixes several transcribers and the dialects of Myanmar and Thailand and has two or more forms for many words; its own guide says that Mon readings are
too irregular for a program.

**Ordinary words do better than the list.** Words of the development part by how often they stand in Mon texts (the Universal Declaration and seven Wikipedia articles, counted inside the
unspaced phrases), with the folds:

| words | n | right | right but for one phone | PER |
|---|---|---|---|---|
| 20 times or more | 87 | 83% | 93% | 7.7% |
| 5 times or more | 177 | 76% | 89% | 11.6% |
| never | 396 | 57% | 72% | 20.0% |
| one syllable | 381 | 77% | 89% | 11.0% |
| more than one syllable | 287 | 47% | 64% | 22.2% |

So the common native words are mostly right, long and Pali words are wrong half of the time. The counts are of single words; a whole phrase, where presyllables meet the word before, was not measured.

Changed on 2026-12-23. Rules: ိၚ် is oiŋ after every clear consonant (အခိၚ် ʔəkʰoiŋ), a short ဥ before a consonant is ʔuʔ (ဥပမာ), a presyllable ဖ is hə like the other breathy or aspirated ones.
These three are read off the list (two or three words each), no source names them. Folds, each for pairs that stand side by side in one entry of the list: a, aʔ and ə in a presyllable (ပ္ဍဲ pəɗɔə,
paʔdɔa), a and ə as the end of a diphthong, final i e j and o w, ɪ i, ʊ u. The presyllable fold also hides a real a of an open first syllable.
Not scored, then: the vowel of a presyllable (18 words; 61.5% without that line), the end of a diphthong as a or ə (4 words; 63.6%), and the letters of the glides. Without any of the new lines 60.5%, with them 64.2%.

| | seen (436) | unseen (232) |
|---|---|---|
| before | 61.0% | 57.3% |
| new rules, old folds | 61.9% | 57.8% |
| new rules, new folds | 65.8% | 61.2% |

Sources: M. Jenny, "The Verb System of Mon" (2005), chapters 1.5, 2, 5, 6.3; Wikipedia "Mon alphabet", "Mon language"; Chan's numerals (Numeralbank copy, M. Jenny).

## Known gaps

* The spelling is historical: ံ is m or ʔ, ု ူ ဳ have more than one value, some final letters are silent. The rules take the commonest.
* Pali words with unwritten vowels are often wrong.
* Words written without a space are read as one, so a bare consonant before the next word becomes a presyllable; from a million on the digits are read.
* The vowel of ကေုာံ "and" (read kom) is in no source at hand. The special form of 5 in 15 and 25 (ʔiʔsɔn in Chan) is not produced.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **54.6%** of 152 words, 22.6% phone errors (without the folds of `tools/collapse_mnw.py`: 32.9%).
