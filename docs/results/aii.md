# Assyrian Neo-Aramaic (`aii`)

Rule file `data/rules/aii.rules`: the literary standard, East Syriac script **with vowel points**. Most text on the web is written
without them, and an unpointed word comes out as its consonants: point the text first. The file adds what the points do
not show: a long consonant between a short vowel and a vowel, schwa in clusters, stress on the last syllable but one.

Heth is `x`, ayin `ʕ`, the soft letters `w ɣ ð x θ`, as in the "Standard" transcriptions of Wiktionary; Urmi and Iraqi koine
speech has `t d` for `θ ð` and often drops the ayin. Letter values: the Epitran map aii-Syrc (MIT) and those transcriptions; the sounds and the
stress on the penult: Wikipedia "Suret language". Number words were checked against the Wiktionary entries of the numerals.

WikiPron has the unpointed page titles, so the gold is made with `tools/kaikki_gold.py` from the headword lines
(kaikki.org extract of the English Wiktionary, CC BY-SA, evaluation only), accent tag "Standard".

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev, 2026-12-23 | 4,597 | 54.0% / 10.9% | 87.6% / 2.5% |
| **test** (one look, 12-22) | 1,129 | 51.8% / 12.0% | **72.9% / 6.0%** |

espeak-ng has no voice. The gap between the two scores is notation: editors write zqapha `ɑː` or `aː`, put the schwa of a
cluster in or leave it out, and write a long last consonant (`tools/collapse_aii.py`). On 2026-12-23 the fold was widened (length of
e i o u, for which the vowel table of Wikipedia "Suret language" has one phoneme each; a consonant written long before another one;
zqapha written ɑ without length): it gives 11 of the 13 points gained on dev, the new rules one to two (old rules, old fold: 74.9%; new rules, old fold: 76.4%; old rules, new fold: 86.5%).

Not scored, with the figure when the line is taken out of the fold: the length of e i o u (80.8%), a long consonant before another one or at the end of a word, written `Cː` (80.2%) or twice (86.2%), a shortened zqapha
in a closed syllable (85.3%) or at the end (87.3%), and whether aw begins with zqapha or pthaha (87.4%). A long consonant before a schwa (`ʔakkəθɑː`) is scored: we write `ʔakθɑː`, and these 48 words count as errors.

The rules: `ܹܝ` stays long before a last consonant, zqapha before a waw that closes the syllable is short (ܝܵܘܡܵܐ), `ܒ̮` is v, a last
yodh behind a consonant is silent (ܐܲܢ݇ܬܝ), the ten of the teens keeps its ayin single.

Known gaps: the choice between editors (heth `x` or `ħ`, `t͡ʃ` or `t͡ʃˤ`), long consonants after `ܘܼ` outside the noun and verb patterns, `ḇ` as `v` or as a rounded vowel (`ܫܲܒܼܥܵܐ` ʃoʕɑː), long or short `e i o` before the last consonant, loans without the long consonant.
