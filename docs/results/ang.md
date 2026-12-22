# Old English (`ang`)

Rule file `data/rules/ang.rules`. Variety: West Saxon, classroom pronunciation with the allophones written out: f þ s
[v ð z] between voiced sounds, `h` [x ç], `hl hn hr hw` l̥ n̥ r̥ ʍ, `g` ɡ ɣ j, `c` k tʃ, `cg` dʒ, `sc` ʃ, `ng` ŋɡ or ndʒ.
Macrons, acutes and dotted ċ ġ of modern editions are read. Texts without them get vowel length from about 6,000
context rules learned from the headwords of Bosworth-Toller (CC BY 4.0; `tools/ang_length_rules.py`), and palatal c g
from hand-written contexts. Letter values written from general knowledge, no description opened; checked against the
dev part of ang_latn_narrow.

Numbers: the Wiktionary number module for Old English (1 to 100, þūsend, the unit first with and); the poetic and later variants (endleofan,
sixtiġ) are not used. From 1,000,000 on the digits are read.

## Accuracy

Gold: WikiPron `ang_latn_narrow` (phonetic; the broad file writes the same words phonemically), split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 23115 | 39.4% | 10.4% | 74.8% | 4.1% |
| test (scored once) | 5841 | 39.0% | 10.4% | 75.0% | 4.0% |

## Known gaps

* Length of the vowels in rare stems and inside compounds without macrons.
* f þ s at the seam of a compound are read as inside a word (`domhusum` with [z]).
* Verb and noun prefixes other than `ge- be- a- for-` are read with initial stress.
