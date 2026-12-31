# Afrikaans (`af`)

`af.l2s` + `af.lex` (in the wheel, 0.35 MB): letter-to-sound decision trees (`src/l2s.rs`) trained on 15,455 words of the
NCHLT-inlang (CC BY 3.0) and Lwazi (CC BY 2.5 ZA) pronunciation dictionaries, and the 613 words of them the trees misread or that
hold c q x z (`tools/af_build_lex.py`). The dictionaries have no stress: the tool places it by its own rules (first
syllable, not after be- ge- ver- her- ont-, loan endings), so stress is the weak part. The letter rules of `src/af.rs`
read words with c q x z that are not listed, and everything when the files are missing. Notation follows espeak-ng's `af` voice (`ɐ` short a, `ɑː`, `ə`, `œ`, `iə`,
`ʊə`, `œy`, `x` for g, stress `ˈ` before the vowel). Afrikaans is the hardest of this batch for a rule engine: vowel
quality depends on the syllable (open or closed) and on stress, and compound words carry a second stress the spelling
does not show.

## Trees against rules (2026-12-22)

"za_lex" is the Afrikaans dictionary of https://github.com/NWU-MuST/za_lex (27,380 words with stress; its licence
note says share-alike, so it is used for scoring only), without the words of the two training dictionaries, split by
sha256(word) % 5: bucket 0 is the test, scored once. Collapsed with `tools/collapse_af.py`; "exact" keeps length and the
primary stress.

| set | n | before (rules) | after | espeak-ng |
|---|---|---|---|---|
| za_lex dev | 13,019 | 62.9% (PER 6.7%) | 82.5% (PER 2.9%) | 79.3% (PER 3.8%) |
| za_lex test | 3,225 | 62.9% (PER 6.7%) | **83.1%** (PER 2.9%) | 79.1% (PER 3.8%) |
| za_lex test, exact | 3,225 | 43.0% | **64.5%** | 55.3% |
| WikiPron, all (development) | 2,076 | 84.6% (PER 3.8%) | 86.0% (PER 3.7%) | 83.4% (PER 4.8%) |
| WikiPron, frequency-weighted (development) | 987 | 98.8% (PER 3.0%) | 99.0% (PER 2.6%) | 98.2% (PER 3.5%) |

Still wrong: stress of loans the ending rules do not cover (Amerikaner, biblioteek, augustus) and of -kundig(e) -end(e)
derivations; names in English or French spelling.

## Rules only, accuracy vs Wiktionary (WikiPron `afr_latn_broad.tsv`)

`tools/eval_acc.py af --words <lower-case gold words>` with `tools/collapse_af.py` (folds the gold's glide marks `ʊə̯ ɪə̯ œʏ̯ ɛi̯`,
`χ`/`x`, `ɦ`/`h`, `ɑ ɐ a`, `ɛ æ`, `ɔ`, `ɪ`, `œy`/`œi`, length and stress). Proper names are excluded (the gold respells
them); the word list is the 1 961 lower-case entries.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| lower-case gold (1 961 words, uniform) | 84.6% | 3.6% | 84.2% | 4.4% |

The rules were adjusted while reading this same gold (in-sample; no held-out set), so the margin over espeak is not a
real gain: **parity**, not an improvement. The remaining misses fall into groups that rules alone do not settle:

- compounds: the second member keeps its own stress (`bandopnemer` `bantɔpniəmər`), so a short `e` or `o` inside it reads
  long or full where the rules reduce it; no compound splitter is included;
- schwa vs `ɛ` in unstressed closed syllables (`adres`, `boeket` against `-el -er -en`);
- the prefixes `be- ge- ver-` are guessed from the letters after them (an onset test plus a short exception list:
  `beter`, `besig` ...), the gold contradicts some (`besig` `biəsəx`);
- `n`+`g` across a morpheme border (`aangaan`), final `d` after `n` (`donder` `dɔnər` drops it in the gold), `-ig` as `əx` or `ix`;
- loan words and names.

## Rules in short

Single vowel letters: open syllable (one consonant then a vowel) long (`a` `ɑː`, `e` `iə`, `o` `ʊə`, `u` `y`) when stressed, short
otherwise (`ɐ ɛ ə ɔ œ`); `i` is `ə` when closed. Digraphs and trigraphs as listed in the module header (`eu ui ou ei ie oe`,
`eeu ooi oei aai`, `eë ië oë oeë`). `g`/`ch` `x`, `v` `f`, `w` `v`, `sj` `ʃ`, `-tjie` `ki`, `ng` `ŋ`; `b d` become `p t` at the end of a
word and before a consonant (not after `r`). `'n` is `ə`. Stress: first syllable, after the unstressed prefixes
(`be- ge- ver- her- ont- onge-`), and on the stressed loan suffixes `-eer -ering -iteit -ent -aal -ant -ier` after one
consonant (not in native compounds such as `moedertaal`, `binnekant`). `cardinal`: `een en twintig`, `honderd en een`, `duisend`.

## 2026-12-23

* Abbreviations are read in full: *bv. ens. asb. bl. etc. mnr. mev. d.w.s. m.a.w. a.g.v. i.p.v. v.C. n.C.* (Afrikaans Wikipedia "Afkorting", which says they are always
  read so; Wiktionary; d.w.s.: Afrikaans Wiktionary). Before, the letters were read as a word.
* Ordinals in digits: *4de* vierde, *1ste* eerste, *21ste* een en twintigste (number list of Wiktionary); before, *de* was read as a word.
* *sh* of names is `ʃ` at the ends of a word and before a consonant (*Bush, Show, Bishkek*); *huishoudelik* keeps s + h. *NSA-hoof* spells the acronym.
* Abbreviations of the list of af.wikipedia.org Afkorting: `a.s. jl. e.a. e.d. e.d.m. afd. afb. fig.`

## 2026-12-23: sources in the language itself

Abbreviations `n.v.t. vm. nm. genl.` (Afrikaans Wiktionary and Wikipedia), and `R50`, `R3,5 miljoen`: rand after the
number. WikiPron development words unchanged.

## Stress of loans, voice at seams, letter names (2026-12-23)

- The dictionaries have no stress, and the tool that places it puts most loans on the first syllable. A list of Romance and Greek endings now moves the mark: `Afrikaans`, `biblioteek`, `publikasie`, `polisie`, `politiek`,
  `kultuur`, `direkteur`, `Januarie`, `ekonomie`, `museum`; adjectives in *-iese* have it on the syllable before (`ekonomiese`, `politiese`; not `presiese`, `verliese`, `adviese`). *on-* before *be- ver- ont- her-* and *mis-* before a verb leave it to the stem (`onbekend`, `misken`, `misverstaan`);
  nouns and adjectives keep it on *mis-* (`misdryf`, `mistig`). A compound with a loan as its last part keeps the stress of the first part (`treinstasie`, `watertemperatuur`): by a list of about 50 such loans in `src/af.rs`. The vowels do not change.
- *b d* before a voiceless consonant are `p t` (`aandklok`, `veldfliek`, `subsidie`).
- *dj* at the start is `dʒ` (`djy`, `djou`), as *tj* is `tʃ`.
- `tools/collapse_af.py` folds two spellings of the gold: `uə̯` with `ʊə̯` for *oo*, and `w` with `v` after `t k s d` (Wikipedia, "Afrikaans phonology").
- Letters are said as *bee, see, dee, gee, jee, pee, tee, vee, wee* with the vowel of *ee*, `iə` (`P` `piə`, `V` `fiə`).

Both parts are development figures: the second was not read, but every candidate rule was scored on it too.

| Development words | before | scoring fold only | now |
|---|---|---|---|
| 1,360, errors read | 84.71 % | 85.00 % | 85.96 % |
| 716, errors not read | 88.55 % | 89.11 % | 89.66 % |
| all 2,076 | 86.03 % | 86.42 % | 87.24 % |

The word list has no stress marks. Main stress against the marked words of English Wiktionary (1,256 words): 76.9 % to 80.5 % (817 read), 82.5 % to 82.9 % (439 not read): nearly all of the gain is on the words that were read.

## 2026-12-25: frequent words

- `data/af_stress.txt`: loans (`regering`, `president`, `minister`), adverbs and verbs with *oor- onder- om- af- uit-* whose main stress the endings do not show, written by hand. Main stress on the words of za_lex (a fifth of them kept aside), weighted by use: 9.95% wrong to 2.0%.
- `ANC EFF` are read as Afrikaans letters.

## 2027-01-01: words, short forms and loans

- Stress of 80 more words; English words in Afrikaans sounds.
