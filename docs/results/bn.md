# Bengali (`bn`)

A letter tagger, with rules (`src/bn.rs` on `src/indic.rs`) as the fallback. Notation is espeak-ng's (`ɔ`, `ɟ`, `tʃ`, `ɾ`, `kʰ`, `æ`).

## Rules (fallback)

* Inherent vowel `ɔ`, raised to `o` when the next vowel is `i` / `u`.
* Final inherent vowel dropped after a single consonant; kept after a conjunct, in `-ীয় -িত`, and in a
  short list of frequent words (`ছিল ʧʰilo`, `গত`, `কত`, `যেন`, ...).
* Medial: the second syllable's inherent vowel goes in VC_CV (`করতে`, `আমরা amra`); a word-initial `অ` does
  not open that frame (33 of 33 `অCCV` words keep it in the gold).
* `য়` is silent after `ে ɔ o`, replaces `ি` by a glide (`নিয়ে nje`); independent `ই` after a vowel is `j`
  (`এই ej`); `ওয়` is `w`; `ক্ষ` `kkʰ`; `জ্ঞ` `ɡɡ` (`ɡ` word-initially, and `া` after it is `æ`: `জ্ঞান ɡæn`); a ya-phala after a cluster is silent (`লক্ষ্য lɔkkʰo`, `স্বাস্থ্য ʃastʰo`); `র্য` `ɾɟ`; other `C্য` doubles the consonant, and
  word-initially `C্য` + `া` / inherent vowel is `æ`; `স` is `s` before a dental/labial in a conjunct, `ʃ` elsewhere.
* `ং` `ŋ`; `ঁ` nasalises the vowel. Stress: first syllable only (espeak also writes secondary stress).

## 2026-12-22: letter tagger, Bangladeshi standard

Words are read by a letter tagger (`src/lettag.rs`): every letter picks a phone string out of the ones a dictionary shows for
it, by an averaged perceptron over the letters around it and the readings already chosen, with beam search. The model
(`data/bn.ltag`, about 0.6 MB, compiled in) was trained by `src/bin/lettag_train.rs` on four fifths of the Bengali pronunciation dictionary of
Google's language-resources (CC BY 4.0, see NOTICE; `tools/google_lex.py` converts it). The words are split by sha256(word) % 5:
bucket 0 is `test`: not trained on, scored once, never used for a rule or an error list (a few rows of the raw file were seen before the split was made). The rules below read only what holds a letter the model does not know.

The default is the **Bangladeshi standard**, which is what that dictionary transcribes. On top of it `src/bn.rs` keeps the nasal
vowels of the spelling (`ঁ`; the source leaves them out) and `ɽ` for `ড় ঢ়`, reads `স` as `ʃ` in native stems (`সময়`, `সে`, `সদস্য`: the source
has `s` in a few very frequent words and `ʃ` in nearly all their relatives), fixes eight frequent words (`এমন`, `কেন`, `হলে`, ...), and tells the finite verb
from the participle that is spelled the same: `সে কাজ করে।` `kɔɾe`, `কাজ করে বাড়ি যায়` `koɾe` (13 verbs; end of clause or before `না কি তো` = finite).
Hundreds are two words (`এক শো`), and any number of crores is read before `কোটি`.

| set | before | after | espeak-ng |
|---|---|---|---|
| Google dictionary, test (11 904 words, scored once) | 55.1% | 85.4% | 41.3% |
| Bangla text-to-IPA challenge word list, test (9 917) | 59.0% | 75.4% | 41.8% |
| the same, words not in the Google dictionary (5 413) | 58.2% | 71.7% | not measured |
| the same challenge, words in 3 912 running sentences, test (41 136 tokens) | 66.2% | 86.9% | 52.8% |
| Wiktionary, Dhaka, all 6 502 | 66.9% | 71.4% | 47.1% |
| Wiktionary, Rarh, all 6 520 | 69.3% | 73.7% | 48.7% |

The challenge data (DataVerse / ITVerse 2023) states no licence: evaluation only, nothing from it is shipped. Its `ʈ/t` and `ɖ/d` are not kept
apart and are not scored. Its annotators read `করে` as `koɾe` everywhere, so the finite rule costs points there. The dev half of
these sets was read while tuning: dictionary 98.1% (trained on it), challenge words 59.3% -> 75.8%, challenge sentences 66.1% -> 86.7%. `tools/collapse_bn.py` now also merges `tɕ dʑ` with `tʃ dʒ` and the glide spellings
(`i/j` and `o/u/w` before a vowel); all numbers above, old and new, use it. Google verbaliser test sentences for cardinals (Apache-2.0),
test: 95.6% -> 100.0% of 45.

Weak: `ɔ / o` in learned words, `s / ʃ` in loans and names, `এ` as `e` or `æ` in words outside the dictionary.

`সরকারী` is read with `ʃ` like `সরকার` and `সরকারি` (Wiktionary `সরকার ʃɔɾkaɾ`); the source had `s` in this spelling only.

## Accuracy vs Wiktionary (WikiPron `ben_beng_rarh_broad.tsv`, the Rarh standard)

`tools/collapse_bn.py` merges glide marks, gemination (doubled and `ː` alike), `ɾ r ɹ ɽ`, retroflex vs
dental (`ɖ ʈ ɳ`), `æ/e`, `f` and `pʰ` for `ফ`; it does NOT merge `ɔ` and `o`, so the vowel-harmony rule is scored.

| set | word acc | PER |
|---|---|---|
| top 4 557 frequent gold words (wordfreq-weighted; 2026-12-23) | 86.7% | 4.7% |
| all 6 520 gold words, uniform (2026-12-23) | 73.6% | 5.7% |
| espeak-ng, frequent / all | 69.1% / 48.7% | 12.4% / 12.9% |

The tagger does not train on this gold; the fallback rules and a few fixes were tuned on it.

Weak: Bengali `ɔ`/`o` is lexical beyond the harmony rule (final-syllable `ɔ` stays `ɔ` 60% of the time
even after a high vowel); the deletion of a second-syllable vowel is right for `র ম ন` and wrong for others
(`ঘটনা ɡʰɔʈona` keeps it, `করতে` loses it); `স` as `s` outside conjuncts is lexical.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py bn --all`).

Word-final `য়` is the glide `j` after any vowel (`হয় hɔj`, `সময় ʃɔmɔj`, `প্রিয় pɾij`), `অ্যা` is `æ` (`অ্যাপ æp`), and `ˈ` stands before the first vowel.

## Numbers and symbols

`cardinal()` returns real number words (Indian system with Bengali's 0-99 list, `শো` hundreds, `কোটি` as the largest scale; digits from 10^14); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.

## 2026-12-23

- `1971-এর`: a year with an ending is said in hundreds, as without one.
- The first inherent vowel follows the school rules of Bangladesh and Tagore's essays "বাংলা উচ্চারণ": `o` before `ু ূ ৃ`, `ি`, a ya-phala, `ক্ষ`, `জ্ঞ`
  (`পক্ষ pokkʰo`, `মধ্য moddʰo`), in the ra-phala stems (`শ্রম`) and in two-letter words before `ন ণ` (`বন`, `মন`); `ɔ` in the negative `অ-`, in the prefix `স-` and in loans.
  `হ` before `ম ন ল` comes after it (`ব্রাহ্মণ bɾamhon`, `চিহ্ন ʧinho`), `ঃ` doubles the next consonant (`অতঃপর ɔtoppɔɾ`), `ক্ব` is `kk`, `বিদ্ব-` is `biddo-` with `dd`.
  Sources, all in Bengali, read 2026-12-23: rabindra-rachanabali.nltr.org/print/6712 and /6690; the textbook chapter on sattacademy.com; a list of 50 words
  at prothomalo.com/education/examination/8cw17zb2to.
  654 of the 60 000 most frequent words change. Wiktionary, development part: Dhaka 61.9% -> 61.9%, phone errors 8.7% both; Rarh 64.0% -> 64.0%, 8.2% both. The Dhaka list has `mɔddʰo`
  for `মধ্য`, against these sources, which are followed. The word lists of the 2026-12-22 table were not run again.

## 2026-12-23: readings the spelling rules out

The Wiktionary list is made by a script from the spelling (`Module:bn-IPA` of Wiktionary): its inherent vowel is `ɔ` unless a contributor respells the word, or one of
a few patterns applies. So it has `ɔ` in `জন্য`, `হতে`, `একজন`, `প্রথম`, where the rules of the native sources give `o`. That one difference is 381 of the 812
development words (Rarh, the part that was read) that are still wrong, and 81% of them by frequency. It is not copied. Apart from `ɔ / o` the development words agree in 89.8% (98.0% by frequency).

Changes, from the section on vowel change ("স্বরধ্বনির রূপান্তর") of bn.wikipedia.org "বাংলা ধ্বনিতত্ত্ব" and the 50 school words of prothomalo.com (address above), both read 2026-12-23:

* The tagger's reading is put right where the spelling rules it out: the last `অ` of a longer word is `o` (`যুদ্ধ ɟuddʰo`, was `ɟuddʰɔ`); an inherent vowel is never `a` (`রসুল`); `ৌ` has its `u`
  (`যৌবন ɟoubon`); a `য়` after `ি ী` keeps its vowel (`নিয়তি nioti`, `প্রিয়তম`, `দ্বিতীয়ত`; was `niti`), and so does one before `ন্ত ঙ্ক` (`জয়ন্ত ɟɔjonto`); no syllable is left without
  a vowel before `ঙ্গ ন্ত ম্ভ` or after a ra-phala (`অন্তরঙ্গ`, `আশ্রমে`); `ওই` is `oj` (was `wi`); `অ্যা` is `æ` inside a word too.
* `স` is `ʃ` in more native stems (`সাংবাদিক`, `সপ্তাহে`, `সোনা`, `সৌন্দর্য` শোউন্‌দোর্‌জো) and in native stems inside a word (`একসাথে`, `অসংখ্য`): the source had `s` in one form and `ʃ` in the others.
  This is a list of 45 + 9 stems made by hand (`NATIVE_S`, `NATIVE_S_INSIDE` in `src/bn.rs`), not a rule. After a review it was read again for names and loans: `সিলেট` is out, the source has `s` in all its forms
  and so has en.wikipedia.org "Sylhet" (`sileʈ`); `সাভার`, `সুপারিশ`, `সাজা` stay (en.wiktionary.org: `ʃabʱaɾ`, `ʃupaɾiʃ`, `ʃad͡ʒa`).
* `æ` in the present of verbs in `-এ-` and in `গেছে গেলো গেলেন খেলা` (`দেয় dæj` দ্যায়্, `গেছে ɡæʧʰe` গ্যাছে), and in `খ্যাত` after a prefix (`বিখ্যাত`). The fold merges `æ / e`, so this is not in the scores.
* The fold, notation: off-glides with or without their mark, doubled affricates, a half-length mark. A judgement, not notation: `f` = `pʰ` for `ফ` (one phoneme with two sounds).

155 of the 25 000 most frequent words change; all were read.

| development words (sha256 % 5 > 0) | before | fold | rules |
|---|---|---|---|
| Rarh, read while working (3 489) | 73.4%, 5.7% phone errors | 76.0%, 5.0% | 76.7%, 4.8% |
| Rarh, not read (1 685) | 74.7%, 5.4% | 77.0%, 4.7% | 77.3%, 4.6% |
| Rarh, read, by frequency | 85.8% | 87.2% | 87.6% |
| Rarh, not read, by frequency | 88.8% | 89.8% | 89.8% |
| Dhaka, read (3 477) | 71.1%, 6.2% | 73.8%, 5.4% | 74.5%, 5.2% |
| Dhaka, not read (1 682) | 72.5%, 6.0% | 74.9%, 5.2% | 75.0%, 5.1% |

The third that was not read was scored with every candidate, so all of these are development figures.

Open: the same Wikipedia section says that `অ` after the first letter is mostly `ও` (`জাগরণ` জাগোরোন্). The tagger has `ɔ` in the last syllable of many such words (`শিক্ষক`, `বিবরণ`, `কাপড়`) and `o` in others
(`লেখক`, `কারণ`). Reading `o` in all of them moves the words read from 76.7% to 75.2% (a copy of the rules in Python); no second source for single words was found, so it is left. The nasal vowel after `জ্ঞ` and a silent ma-phala
(`প্রতিজ্ঞা` প্রোতিগ্‌গাঁ) is in both sources but not in the dictionary; the list has it in 12 of 23 words. Not written. `h` at the end of `আল্লাহ`, `শাহ` is kept.
