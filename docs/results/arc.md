# Jewish Aramaic, pointed (`arc`)

Rule file `data/rules/arc.rules`: Aramaic of the Targums, the Talmud and the liturgy in the square script **with vowel points**, in the
values of the Tiberian signs (begadkepat `v ɣ ð x f θ`, long consonants for the dagesh, vocal sheva `ə`), stress on the last
syllable. Not the Ashkenazi or Sephardi school readings. Unpointed words come out as consonants. Numbers to 999,999. Sources of the values: Wikipedia "Aramaic alphabet" (consonants), "Tiberian vocalization" (vowel signs, dagesh) and "Aramaic" (vowels). Letter by letter they
agree with the file but for three signs: the qamats is ɔ in the Tiberian table and ɑ here, as the article on Aramaic gives the long a ("[ɑ], or even tending to" [ɔ]) and the word list
writes it (316 of 348 words of the dev part); the sheva is ă there and ə here; the hataf qamats was o and is now ɔ. The qamats qatan sign (a modern one, o) is in none of them. Checked against the
dev part of the gold (kaikki.org extract).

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
12, תְּלָתִין 30, מאתן 200); 300 to 900 are two words here, one word there. There is no word for zero: 0 is read in Arabic (our choice).

Unpointed text, the usual kind, gives consonants with a helping ə only (`מלכא` mˈəlx): that is not a pronunciation.

**2026-12-23.** Development figures in two parts: the errors were read in the first two thirds only (read / not read), but both parts were scored while the rules were tuned, so neither is an unseen figure. 69.8% / 66.4% to 70.6% / 66.4%: a dagesh after a written u is a long consonant too (`רוּמָּנָא`). The 74 wrong words read: 15 have stops for the fricatives (another school
reading), 15 a short consonant where the points have a dagesh, 12 leave out the vowel of a hataf sign, 32 others (the headword is pointed in another way than the transcription, or single words). None of this is folded.
