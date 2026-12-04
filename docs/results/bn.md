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
| top 4 557 frequent gold words (wordfreq-weighted) | 81.1% | 7.6% |
| all 6 520 gold words, uniform | 64.8% | 7.8% |
| espeak-ng, frequent / all | 68.9% / 48.7% | 12.4% / 12.9% |

(With `ɔ` and `o` merged the same output scores 89.2% / 75.4%.) Rules were tuned on this gold; no
held-out split.

Weak: Bengali `ɔ`/`o` is lexical beyond the harmony rule (final-syllable `ɔ` stays `ɔ` 60% of the time
even after a high vowel); the deletion of a second-syllable vowel is right for `র ম ন` and wrong for others
(`ঘটনা ɡʰɔʈona` keeps it, `করতে` loses it); `স` as `s` outside conjuncts is lexical; digits stay digits.
