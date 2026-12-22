# Jewish Aramaic, pointed (`arc`)

Rule file `data/rules/arc.rules`: Aramaic of the Targums, the Talmud and the liturgy in Hebrew letters **with vowel points**, in the
values of the Tiberian signs (begadkepat `v ɣ ð x f θ`, long consonants for the dagesh, vocal sheva `ə`), stress on the last
syllable. Not the Ashkenazi or Sephardi school readings. Unpointed words come out as consonants. Numbers to 999,999. Letter values written from general knowledge, no source opened; checked against the dev part of the gold (kaikki.org extract).

**Status: indicative.** The gold (pointed headwords of the kaikki.org extract, `tools/kaikki_gold.py`) mixes academic,
Sephardi (`d t ɡ` for `ð θ ɣ`) and Ashkenazi transcriptions and writes the points of the headword inconsistently.

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 355 | 20.3% / 26.9% | 68.7% / 7.4% |
| test | 79 | 21.5% / 28.0% | 59.5% / 9.9% |

Test was scored twice: 60.8% / 9.7% before a bug in the order of shin dot and dagesh was fixed (found on our own examples, no
test errors were read), and the number above after it. The fold (`tools/collapse_arc.py`) drops vowel length, the vocal sheva and a
final aleph written `ʔ`, and joins `ɑ a æ`.

Numbers: the Wiktionary number module for Aramaic and the Wiktionary entries (masculine forms; חְדַעְסַר 11, תְּרֵעְסַר
12, תְּלָתִין 30, מאתן 200); 300 to 900 are two words here, one word there.

