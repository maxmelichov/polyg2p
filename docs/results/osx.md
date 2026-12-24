# Old Saxon (`osx`)

Rule file `data/rules/osx.rules`. The language of the Heliand, in normalised spelling (â or ā, ƀ đ) or plain spelling. Marked length is read;
without marks the long vowels come from a list of stems. `ê ô` are the open ɛː ɔː, `ē ō` the close eː oː. Inside a word `ƀ b f` are [v] and `th s`
[ð z] between voiced sounds; `g` [ɣ], [x] at the end, [ɡ] after n, final `ng` ŋk; `c` is k also before e i, ts in Latin loans; `h` before a consonant [x].
Stress on the first syllable, on the second after gi- bi- far- te- and in verbs in a-.

Sources: F. Holthausen, "Altsächsisches Elementarbuch" (1899), § 38 to 73; German Wikipedia "Altsächsische Sprache", section "Aussprache".

Numbers: the Wiktionary entries (ên … ahtotein, niguntein, twêntig … sehstig, antsivuntig, antahtotig, antniguntig, hunderod, thūsund) and
the descendants listed on the Wiktionary pages of the Proto-Germanic and Proto-West Germanic numerals.

## Accuracy

Gold: WikiPron `osx_latn_broad` and Wiktionary `wikt_osx` (words without length marks; transcribers disagree on e o and g), split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev, present rules, both lists | 267 | 56.6% | 11.7% | 81.3% | 4.7% |
| dev, present rules, WikiPron part only | 191 | 54.5% | 12.2% | 82.7% | 3.9% |
| the same without the new fold | 191 | 54.5% | 12.2% | 72.8% | 6.1% |
| dev, earlier rules | 195 | 62.1% | 9.4% | 81.0% | 4.3% |
| test, earlier rules (scored once) | 55 | 54.5% | 12.2% | 69.1% | 6.8% |

The broad score fell on purpose: the present rules write the grammar's voiced medial `s th` and voiceless final `g` (Holthausen § 51 to 62), which the
word list, a phonemic notation, does not write. The fold of `lang` (`tools/collapse_osx.py`) takes them as one: ð and θ, z and s, and x and ɣ at the end of a word. So where a *th* or *s* is voiced, and whether
a last *g* is [x] or [ɣ], is not scored; without these three pairs both lists give 76.0%. The test was not repeated.

## Known gaps

* Length in plain spelling is only partly recovered (endings, rarer stems).
* `god` (God) and `gōd` (good) need the mark; `god` is read short.
* Texts that mark every long vowel with a circumflex get ɛː ɔː for all long e o; unmarked stems are told apart only when frequent.
