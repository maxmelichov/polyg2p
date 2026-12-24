# Fala (`fax`)

Rules in `data/rules/fax.rules`, for the spelling of the Wiktionary entries: `x` ʃ, `xh` ʒ, `sh` z, `dx` d͡ʒ, `j` x, `nh` ŋ, `v` b, `z` and soft `c` θ. Stress as in
Spanish (accent, else penult, last after a consonant or a falling diphthong): our assumption, no source states it.

**Score.** Reference: WikiPron `fax_latn_broad` (evaluation only). Development part: **100.0%** of 527 words, no folds. The values of `sh nh` were read off this part and those of `xh dx j`
were first found there, so the number is circular: it says how regular the list is, not how good the rules are. The list has no stress marks: stress is not measured.

Sources: Wikipedia "Fala language"; F. Castro Piñas in Límite 18 (2024) for `x xh dx`; Chan's "Numeral Systems of the World's Languages" (J. E. Gargallo Gil).

## Known gaps

* The stress rule has no source; only the stress marks of the number words in Chan's table (`ondi`, `dudentus`, `dedaséis`) agree with it.
* No official spelling; texts that write otherwise (`y` for ʒ, Portuguese-like spelling) are read by the same letters.
* `i` after the tens, 300 to 900 and the million are built by pattern, not from a source. The number words are those of one variety (`dodi`).

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **99.2%** of 128 words, 0.1% phone errors.
