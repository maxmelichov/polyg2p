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

`sh ts c j r r̃ y` -> `ʃ tsʼ tʃ dʒ ɽ r j`; `ky gy ƙy` -> `kʲ ɡʲ kʲʼ`; `kw gw ƙw` -> `kʷ ɡʷ kʼʷ`; `ƴ` -> `ʔj`; a word-initial
vowel gets `ʔ`; `ai au` stay two letters. `cardinal` writes `goma sha ɗaya`, `ashirin da biyu`, `ɗari biyu`, `dubu ɗaya`.

## Known gap

A leading ASCII apostrophe (`'yar`, `'ya`) is dropped by the shared tokenizer before the word reaches the module (it only
keeps it for short clitics), so write `ƴar` / `ƴa`. Inside a word the apostrophe is read (`na'ibi` `naʔibi`).

## 2026-12-22

No letter rule changed: 99.1% before and after on the WikiPron development words. Clock times, `-5`, `5–10 kg`, thousands and units (`5 km`, `120 km/h`) are read; so are `Alh. Mal. Dr. Prof. d.s.`.
Tone and vowel length are still not written: the only lists that have them are CC BY-SA.

`ky gy ƙy` are now the palatalised velars `kʲ ɡʲ kʲʼ` (`kyau` `kʲau`, `ƙyama` `kʲʼama`), before `tʃ dʒ tʃʼ`: Wikipedia "Hausa language" lists
them beside `tʃ dʒ` and gives only Gaananci, in Ghana, as merging the two. The gold writes them `c ɟ cʼ`; `tools/collapse_ha.py` folded that
with `tʃ dʒ` and no longer does (99.1% before and after). `kky kkw` are long (`kyakkyawa` `kʲakʲːawa`). `k'y k'w` read as `ƙy ƙw`.
In names `ck` is one `k` and a `y` between a consonant and anything but a vowel is `i`, also after `k g`, whose palatalised
forms stand only before a vowel (`Rick`, `Perry`, `Kentucky` `kentuki`, `Egypt` `ʔeɡipt`).

## 2026-12-23

Read from a phonology course written in Hausa, "Tsarin Sautin Hausa" (HAU 112, National Open University of Nigeria, nou.edu.ng):
`n` is `ŋ` before a velar and at the end of a word (`can` `tʃaŋ`), `ɲ` before `y` (`hanya` `haɲja`), and a final `n` takes the place of the next word (`gidan Bala` `ɡidam bala`);
`f` is the bilabial `ɸ` (`fy` `ɸʲ`); the last vowel of a question is long (`Bala ya gudu?` `ɡuduː`). The course says too that everyday spelling shows neither tone nor length.
`tools/collapse_ha.py` now folds `ŋ` before a velar or at the end and `ɲ` before `j` with `n`, and `ɸʲ` with `fj`, since the broad gold writes the phoneme. On the 1,464 development words of the broad list that gives
99.0% before and after; without the new folds the same words fall from 98.8% to 92.3%. In the narrow list, which writes the sounds, all 51 development words with a final `n` have `ŋ`.
