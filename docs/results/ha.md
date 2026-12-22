# Hausa (`ha`)

Rules only (`src/ha.rs`), no lexicon or model. Input is Latin "boko" script with the hooked letters `ɓ ɗ ƙ ƴ` (or the
plain-keyboard `b' d' k'`). espeak-ng has no Hausa voice, so there is no espeak baseline; symbols follow the IPA set
espeak and the project vocabulary share (`ɓ ɗ ʼ ɽ ʔ ʃ dʒ tʃ`, ejectives written with `ʼ`, length with `ː`).

## What is not predicted

The spelling writes neither **tone** nor **vowel length**. The output is toneless with short vowels, so it is a correct
segmental transcription but not the full Hausa pronunciation (`baba` is `baba`; the gold has `báː bà`). No sourced
rule recovers them from spelling and none is guessed. Consonant length is written (`ll`, `nn`, `jj`) and is kept as `Cː`.

## Accuracy vs Wiktionary (WikiPron `hau_latn_broad.tsv`)

`tools/eval_acc.py ha --all --no-espeak` with `tools/collapse_ha.py`: tone, length and every diacritic are dropped on both
sides; `ɽ`/`r` and `dʒ`/`ʒ` are folded; geminates are folded to one letter.

| set | polyg2p word acc | PER |
|---|---|---|
| whole gold (1 857 words, uniform) | 99.1% | 0.2% |

Remaining misses are Arabic and English loans the gold respells (`Ahmad` `ʔamad`, `Mustapha` `mustafa`, final `f` -> `p` in
`kaf`, `tukuf`), `tsintsiya` where the gold has an `n` the spelling does not, and `ts` read as `sʼ` or `tsʼ` (both are in
the gold; we write `tsʼ`).

## Rules

`sh ts c j r r̃ y` -> `ʃ tsʼ tʃ dʒ ɽ r j`; `ky gy ƙy` -> `tʃ dʒ tʃʼ`; `kw gw ƙw` -> `kʷ ɡʷ kʼʷ`; `ƴ` -> `ʔj`; a word-initial
vowel gets `ʔ`; `ai au` stay two letters. `cardinal` writes `goma sha ɗaya`, `ashirin da biyu`, `ɗari biyu`, `dubu ɗaya`.

## Known gap

A leading ASCII apostrophe (`'yar`, `'ya`) is dropped by the shared tokenizer before the word reaches the module (it only
keeps it for short clitics), so write `ƴar` / `ƴa`. Inside a word the apostrophe is read (`na'ibi` `naʔibi`).

## 2026-12-22

No letter rule changed: 99.1% before and after on the WikiPron development words. Clock times, `-5`, `5–10 kg`, thousands and units (`5 km`, `120 km/h`) are read; so are `Alh. Mal. Dr. Prof. d.s.`.
Tone and vowel length are still not written: the only lists that have them are CC BY-SA.
