# Slovenian (`sl`)

The stress target is met only with the optional data pack; the rules alone do not reach it.

Rules (`src/sl.rs`) plus an optional data pack built from Sloleks 3.0 (CLARIN.SI 11356/1745, CC BY-SA 4.0,
manually checked part only): `sl.lex` (form -> finished IPA with stress, length and vowel quality), `sl.sfx`
(ending -> stressed vowel from the end) and `sl.vq` (context -> vowel symbol). All three live in the data
pack, not in `src/`. Without the pack the stress is on the penultimate vowel (on the stem before `-ami -imi -ega` and `-nica`), every `e o` is open and nothing is
long. The pitch accent is not written.

## Accuracy vs Wiktionary (WikiPron `slv_latn_broad.tsv`)

Through `tools/collapse_sl.py`: drops accent marks, length and stress and merges `e ɛ ə`, `o ɔ`; the glide
`u̯` and a word-final / pre-consonantal `ʋ` are one phone.

| set | word acc | PER |
|---|---|---|
| held-out 10% of the gold words (md5 of the word, 493 words, rules only) | 96.2% | 0.65% |
| all 5 177 gold words, uniform, rules only | 95.9% | 0.7% |
| espeak-ng on the same list | 88.9% | 2.6% |

Expert passage (Wikipedia "Slovene phonology", first sentence of the North Wind text, 96 phones, after
removing the glottal stop and the `ɪ` notation that the passage writes and this module does not): PER 4.2%
(pass is 10%). The misses are `kateri` (`ɪ` for `i`), final devoicing of `od` before `nj`, and the `v topel` word
boundary.

## Stress

Held-out sets are forms of lemmas, kept out of the lexicon, the ending table and the stress tagger. Lexicon off, so every
word goes through the stress tagger alone. The scorer counts nuclei before the stress mark and does not count the glide
`u̯` (written for `v` before a consonant) as a nucleus; the first version of this page did, which put the ending-table
baseline at 75.4% instead of 79.0%.

| model | dev (forms of 10% of the lemmas, 88 480 forms) | fresh test (76 405 forms) | gate |
|---|---|---|---|
| ending statistics (first version of this PR) | 79.0% (75.4% with the old scorer) | not scored | 88% |
| character-level stress tagger (`sl_stress.g2p`, int8, 0.75 MB) | 91.0% DEV | **91.4%** (met) | 88% |

The tagger is the encoder trunk of `tagger.rs` (4 layers, width 128) over the letters, one logit per letter, the stressed
syllable being the nucleus with the largest logit. Trained for 30 epochs on 705 016 forms. The fresh test was cut from
forms of former-training lemmas (10% of the lemmas by md5 of `f7|lemma`, a form counts only if all its lemmas are in that
tenth) before any model work, and the model was retrained from scratch without them; it was scored once
(`tests/locked/LOOKS.tsv`). The earlier 10% held-out set was scored many times while choosing the model, so it is dev.
Learning curve on dev (8 epochs): 25% of the forms 85.9%, 50% 88.2%, 100% 89.6%.
Limit of the number: held-out lemmas can share stems with training lemmas (prefixed derivatives); that is also true of
new words in text.

Running text (3 589 Tatoeba sentences, 17 508 tokens): lexicon hit rate 97.2% with the shipped pack, 89.0% when the
held-out lemmas are removed. Estimated token stress error = (1 - hit) x (1 - G2); with G2 = 91.4%, 0.2%
shipped and 0.9% with the held-out pack (limit 3%): met.

Native-accented running text (G3b): not run, no free accented running text was found.
Sources: Sloleks 3.0 manual part (CLARIN.SI, CC BY-SA 4.0) for the pack; the pack is not in the repo.

## Numbers in running text (2026-12-22)

`src/slavic_num.rs` gives a number the case and gender of its sentence: `2 knjigi` dve knjigi, `5. maja` petega maja, `v 21. stoletju` v enaindvajsetem stoletju. Preposition, noun ending, month, year
and century words decide; units, thousands and millions are written out before the number is read. 1 is `en pes`, `v enem dnevu`, `eno mesto` by `data/one_forms.tsv` (Tatoeba, Common Voice; endings counted in Europarl); before an unknown word it is the counting word `ena`.

1 before the genitive in -a of a masculine noun, which is the accusative of a living being, is `videl sem enega študenta` (`data/counted_case.tsv`, from Tatoeba).

Benchmark: Tatoeba and Common Voice sentences with spelled-out numerals, the numerals rewritten as digits; right = the digits are read exactly as
the writer spelled them (for espeak-ng: as espeak-ng reads the spelled-out sentence). Cut by sha256 of the sentence before
scoring; test was scored once.

| set | part | n | before | after | espeak-ng |
|---|---|---|---|---|---|
| spelled-out numerals | dev | 151 | 67.5 % | **92.0 %** | 60.9 % |
| spelled-out numerals | test | 26 | 65.4 % | **84.6 %** | 53.9 % |

## Changes of 2026-12-23

- `v` before a syllabic r stands before its schwa and is `ʋ`: `vrh` ʋˈərx, `vrt`, `čvrst` (Wikipedia, *Slovene phonology*: vŕh [ˈʋə̂ɾx]).
- `idr.` is `in drugi` (Slovenski pravopis); `15 tekem` is no longer taken for a dative; `Ludvik XVI.`, `II. svetovna vojna` are ordinals.

## 2026-12-23: faults of the text pass

`ol` before a consonant is ou̯ in the roots with an old syllabic l (volk, dolg, poln, solza, jabolko; en.wikipedia "Slovene phonology" states the change and that it is not predictable, so the roots are listed; the WikiPron list agrees with 38 of its 42 words of these roots, a count made on the whole list); °C is read; tel. pribl. t. j.; SŽ by letter names. spolni, spolnost have another root and keep the l. evro is masculine (en evro). min and kWh are read (dve minuti, ena kilovatna ura); 101 agrees too (sto en kilometer).

## Voicing between words (2026-12-25)

A preposition is one with the next word (`z vodo` z ʋˈɔdɔ, `iz hiše` is xˈiʃɛ, `k bratu` ɡ brˈatu), and the end of any word is voiced before a voiced stop or
fricative (`mož dela` mˈɔʒ dˈɛla); shared code: `voicing` in `src/lib.rs`. Before, `z` was read `s` everywhere.

## Stress without the optional files (2026-12-25)

`data/sl_stress.txt`: endings and frequent words, written by hand and checked against Sloleks 3.0. Words of two or more syllables in the FLEURS test
sentences and other running text, right stress by token: 64% -> 90%. A fleeting e is `ə` (`konec` kˈɔnəts, `pomemben` pɔmˈɛmbən, `sem` səm).
The list was written while looking at the same running text, so new text will do somewhat worse; over all 313,000 forms with 100 or more uses in Gigafida,
weighted by use, it is right for 90%.
`tools/sl_lex.py` builds the optional `sl.lex` from Sloleks again (891,618 forms).

## 2026-12-25: frequent words

- `g.` `ga.` `dr.` `prof.` before a name.

## 2026-12-26: English names and loans

- `data/english_loans.txt` (563 words written by hand: names, computers, music, food, sport) keep their English sounds, with the endings of the language: `Michelle` miʃˈɛl, `Smith`; not `jim`, `time`. A word that is also a word of the
  language is left out.

## 2027-01-01: words, short forms and loans

- *vj* and loans (*polfinale*, *skalpel*).
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).

WikiPron, development words (4,151; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 98.1% | 96.8% |
| now | 98.5% | 96.8% |

2027-01-01: `v` before `j` after a vowel is the glide again (*zdravje* `zdrˈau̯jɛ`), as before every other consonant ("before or after a vowel, the pronunciation is bilabial", Wikipedia, *Slovene phonology*).
WikiPron writes the underlying `ʋ` before all consonants, so it says nothing here; `tools/collapse_sl.py` counts both as one phone, before `j` too.
This changes the measure, not only the program. 3,958 development words: under the fold used before, 3,898 right (98.48%, by frequency 96.81%) without the change and 3,886 (98.18%, 96.78%) with it;
under the fold used now, 3,898 (98.48%, 96.81%) both ways.
