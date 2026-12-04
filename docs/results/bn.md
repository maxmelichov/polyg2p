# Bengali (`bn`)

Rules only (`src/bn.rs` on `src/indic.rs`). Notation is espeak-ng's (`ɔ`, `ɟ`, `tʃ`, `ɾ`, `kʰ`, `æ`).

## Rules

* Inherent vowel `ɔ`, raised to `o` when the next vowel is `i` / `u`.
* Final inherent vowel dropped after a single consonant; kept after a conjunct, in `-ীয় -িত`, and in a
  short list of frequent words (`ছিল ʧʰilo`, `গত`, `কত`, `যেন`, ...).
* Medial: the second syllable's inherent vowel goes in VC_CV (`করতে`, `আমরা amra`); a word-initial `অ` does
  not open that frame (33 of 33 `অCCV` words keep it in the gold).
* `য়` is silent after `ে ɔ o`, replaces `ি` by a glide (`নিয়ে nje`); independent `ই` after a vowel is `j`
  (`এই ej`); `ওয়` is `w`; `ক্ষ` `kkʰ`; `জ্ঞ` `ɡɡ`; `র্য` `ɾɟ`; other `C্য` doubles the consonant, and
  word-initially `C্য` + `া` / inherent vowel is `æ`; `স` is `s` before a dental/labial in a conjunct, `ʃ` elsewhere.
* `ং` `ŋ`; `ঁ` nasalises the vowel. Stress: first syllable only (espeak also writes secondary stress).

## Accuracy vs Wiktionary (WikiPron `ben_beng_rarh_broad.tsv`, the Rarh standard)

`tools/collapse_bn.py` merges glide marks, gemination (doubled and `ː` alike), `ɾ r ɹ ɽ`, retroflex vs
dental (`ɖ ʈ ɳ`), `æ/e`; it does NOT merge `ɔ` and `o`, so the vowel-harmony rule is scored.

| set | word acc | PER |
|---|---|---|
| top 4 557 frequent gold words (wordfreq-weighted) | 82.9% | 7.3% |
| all 6 520 gold words, uniform | 65.3% | 7.5% |
| espeak-ng, frequent / all | 68.9% / 48.7% | 12.4% / 12.9% |

(With `ɔ` and `o` merged the same output scores 89.2% / 75.4%.) Rules were tuned on this gold; no
held-out split.

Weak: Bengali `ɔ`/`o` is lexical beyond the harmony rule (final-syllable `ɔ` stays `ɔ` 60% of the time
even after a high vowel); the deletion of a second-syllable vowel is right for `র ম ন` and wrong for others
(`ঘটনা ɡʰɔʈona` keeps it, `করতে` loses it); `স` as `s` outside conjuncts is lexical.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py bn --all`).

Word-final `য়` is the glide `j` after any vowel (`হয় hɔj`, `সময় ʃɔmɔj`, `প্রিয় pɾij`), `অ্যা` is `æ` (`অ্যাপ æp`), and `ˈ` stands before the first vowel.

## Numbers and symbols

`cardinal()` returns real number words (Indian system with Bengali's 0-99 list, `-শো` hundreds, `কোটি`, `শত কোটি` for 10^9; digits from 10^11); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits (and the sentence-final danda) need the shared tokenizer: `indic::ascii_digits` is the
conversion, but `text.rs` does not call it yet.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.
