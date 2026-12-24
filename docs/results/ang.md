# Old English (`ang`)

Rule file `data/rules/ang.rules`. Variety: West Saxon, classroom pronunciation with the allophones written out: f þ s
[v ð z] between voiced sounds, `h` [x ç], `hl hn hr hw` l̥ n̥ r̥ ʍ, `g` ɡ ɣ j, `c` k tʃ, `cg` dʒ, `sc` ʃ, `ng` ŋɡ or ndʒ.
Macrons, acutes and dotted ċ ġ of modern editions are read. Texts without them get vowel length from about
9,700 context rules learned from the headwords of Bosworth-Toller and their inflected forms (CC BY 4.0; `tools/ang_length_rules.py`), and palatal c g
from hand-written contexts and from about 2,300 rules for the seams of compounds, learned from the hyphens of the same headwords (`tools/ang_seam_rules.py`). Together they are a compressed lexicon of the dictionary
(the rules know about 93% of its compounds and about half of new ones). Letter values written from general knowledge, compared with Wikipedia "Old English
phonology"; checked against the dev part of ang_latn_narrow. After the scores below `hund-` of 70 to 120 lost its stress.

Numbers: the Wiktionary number module for Old English (1 to 100, þūsend, the unit first with and); the poetic and later variants (endleofan,
sixtiġ) are not used. From 1,000,000 on the digits are read.

## Accuracy

Gold: WikiPron `ang_latn_narrow` (phonetic; the broad file writes the same words phonemically), split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 23115 | 43.9% | 9.2% | 82.3% | 2.9% |
| test (scored once, before the changes of 2026-12-23) | 5841 | 39.0% | 10.4% | 75.0% | 4.0% |

## 2026-12-23

First round, development figures in two parts: 74.7% to 80.5% on the two thirds whose errors were read, 75.0% to 80.5% on the rest. Both parts were scored
while the rules were tuned, so neither is an unseen figure. The fold is the same.

What was wrong in the 3,892 of 15,365 words read: vowel length only 1,885, palatal or velar c g 632, voicing of f þ s 456, i or j 57, n or ŋ 44, several of
these at once or single words the rest. Now 2,996: length 1,423, c g 472, voicing 471.

- Length: `tools/ang_length_rules.py` wrote rules without a left context for suffixes (-dóm), which then held for every word (`cweþan` with a long e); that is
  repaired. It also learns from more endings, the prefixes ge- be- for-, the past stems of strong verbs (stem vowels of the table in Wikipedia "Old English
  grammar") and spellings with ie for y. The vowel of an open monosyllable is long (`hu`, `swa`).
- Wikipedia "Old English phonology": f þ s are voiceless at the start of the second part of a compound (`manigfeald`, `colsweart`) and
  after an unstressed vowel (`fiftigoþa`); h is [ç] after ie (`gesiehþ`); g stays [ɣ] in `hergian`, `folgian`, `myndgian`.
- Regular in the word list, in both parts: [k] in `sprecan brecan wrecan` and in verbs like `gearcian`, [ɣ] in `lægon`, [j] in `werian`, `werie`, [n]
  of on- un- in- before c g.
- The word list has both [v] and [f] in -feald and -full; the start of a second part is read [f] in both, as the source says. It has [s] in `domhusum`, `arleasum`, where the source
  gives [z] between voiced sounds: not followed.

Second round. Another third (7,703 words, drawn by another hash) was kept out of sight and scored once at the end: 80.4% to 82.0% (the words in sight: 80.5% to 82.3%). In the first round it had been scored with the rest.
After a review of the rules it was scored again and is now a development figure: 82.1% (in sight 82.4%).

- Length: a word of one syllable has no other word to agree with, so it now counts alone (`stan`, `min`, `her`), also the imperative and the first past of verbs
  (`het`, `gebad`) and the conjunctions, prepositions, pronouns and numerals of the dictionary (`oþþe`). The tables of Wikipedia "Old English grammar" are taken in full:
  article, demonstratives, personal pronouns, prepositions, `beon wesan don gan willan`, the past of the preterite-present verbs (`wæron`, `þære`, `hie`, `wolde`).
  The list hardly shows it (+0.4 points); in running text these are the frequent words.
- Seams: the dictionary writes compounds with a hyphen. Where a window of letters is a seam nearly everywhere, f þ s are voiceless and c g ng nc sc are read as at
  the start of a word (`Angelþeod`, `æfengebed`, `is-ceald`): +0.7 points. After el- and ful- the list has [v ð] (`elþeodig`, `fulfremman`); the source is followed here too, at a cost of 0.15 points.
- By the rule of the source, velar between back vowels or after a back vowel lost: `dagum`, `belgan`, `gehergod`, `bisgian`; [ɡ] of a stem after be- for- on- (`begnagan`); ð before -nes.
- By the same source, f þ s voiceless after ge- inside a word (`modgeþanc`, `folcgefeoht`) and after or- (`orsorg`); n + geard is [nj] (`middangeard`).
- Stress: ge- be- a- for- before every beginning of a syllable (`gebropor`, `forgifan` had it on the prefix), and not in `beran`, `forma`, `agan`. Against the hyphens
  of the dictionary, 1,235 of 8,573 words with such a beginning were wrong, now about 550, most of them compounds of a noun in ge- (headwords only; inflected forms were not counted, `forstas`, `bemum`, `aþum` have rules of their own). The word list does not test stress.

## Known gaps

* Length of the vowels in rare stems and inside compounds without macrons.
* f þ s at the seam of a compound are read as inside a word when no rule knows the second part.
* ge- before a vowel that makes a diphthong with it (`geascian`) is read as one syllable.
* Verb and noun prefixes other than `ge- be- a- for-` are read with initial stress.
