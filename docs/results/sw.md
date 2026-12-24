# Swahili (`sw`)

Rules only (`src/sw.rs`), no lexicon or model. Notation follows espeak-ng's `sw` voice: plain `a e i o u`, `ɟ` for
`j`, `ɲɟ` for `nj`, a long vowel written as the vowel twice, stress `ˈ` on the vowel of the penultimate syllable and
`ˌ` on every second syllable before it.

## Accuracy vs Wiktionary (WikiPron `swa_latn_broad.tsv`)

`tools/eval_acc.py sw --all` with `tools/collapse_sw.py`. The gold is small and uneven: 307 usable words (names, loans
and a few hand-written variants), so this is a sanity check, not a frequency-weighted score. The collapse folds `ɑ ɛ ɔ`,
the flap `ɾ`, implosives `ɓ ɗ ʄ ɠ`, prenasalisation written as a superscript or a separate `n`, syllabic nasals and schwa
carriers, length and aspiration.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| whole gold (307 words, uniform) | 97.7% | 0.5% | 96.1% | 1.4% |

The seven misses are gold variants or errors: `Kiswahili` read `kisahili`, `chungwa` / `pwani` / `kweli` with the glide
dropped, `ruksa` with `x`, and the bare `ng'` / `nywa`.

## What the module does

- Digraphs `ch sh th dh gh kh ny ng'` -> `tʃ ʃ θ ð ɣ x ɲ ŋ`; `ng` -> `ŋɡ`; `j` -> `ɟ`; `nj` -> `ɲɟ`; `vy` -> `vj`; `y` -> `j`.
- A word-initial `m`/`n` before a consonant is syllabic (`m̩`) only in words with no other vowel (`mji`, `mtu`, `nchi`),
  the cases where espeak does the same and where the nasal is the penult.
- Numbers: `cardinal` gives the bare counting forms (`kumi na moja`, `elfu mbili`); noun-class agreement of 1-5 and 8
  (`watu wawili`) is not written.

## Not covered

No stress exceptions (espeak leaves a few function words unmarked), no Arabic-loan vowel adjustments, no Swahili letter
names (acronyms use the default path).

Known limitation: the thousands multiplier and the added part are both joined with the same word, so 10 001 and 11 000 are read identically. The language has no separate standard spoken form that the module could use, so none is invented.

## 2026-12-22

No letter rule changed: the WikiPron development score is 97.7% before and after. On 4,522 Tatoeba sentences (CC BY) the
output equals espeak-ng's `sw` voice in 97.0% of them once notation is folded; this shows agreement, not correctness.
Clock times, `-5`, `5–10 kg`, thousands and units (`5 km`, `120 km/h`) are read; so are the abbreviations with a period (`Bw. Dkt. n.k. k.m. s.l.p.`), and a title drops its period before a name.

## 2026-12-23: foreign names and acronyms

The consonant table of Wikipedia "Swahili" has no long consonants and no `ph`: `ck` and a doubled consonant are one consonant (`Auckland` `aˈukland`,
`Buffalo`; `mm nn` stay, `mmoja`), `ph` is `f`, `y` with no vowel behind it is `i`, `gh` at the end of a word is `ɡ` (`Pittsburgh`). An acronym joined by a
hyphen is spelled: `US-China`.

## 2026-12-23: faults of the text pass

The currency stands before its number (dola ishirini, the order of the CLDR); `km 5` is read. 11 000 and 10 001 still sound alike: no source for another form was found. Capitals with a vowel are names and words (DAR ES SALAAM); letters are for those without one and for a short list of parties and unions (ANC, EFF, EAC).
