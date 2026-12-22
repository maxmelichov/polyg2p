# Assyrian Neo-Aramaic (`aii`)

Rule file `data/rules/aii.rules`: the literary standard, East Syriac script **with vowel points**. Most text on the web is written
without them, and an unpointed word comes out as its consonants: point the text first. The file adds what the points do
not show: a long consonant between a short vowel and a vowel, schwa in clusters, stress on the last syllable but one.

Heth is `x`, ayin `ʕ`, the soft letters `w ɣ ð x θ`, as in the "Standard" transcriptions of Wiktionary; Urmi and Iraqi koine
speech has `t d` for `θ ð` and often drops the ayin. Letter values: the Epitran map aii-Syrc (MIT) and those transcriptions; the rest
is general knowledge, no description opened. Number words were checked against the Wiktionary entries of the numerals. Further reading
(not consulted): Maclean, *Grammar of the Dialects of Vernacular Syriac* (1895).

WikiPron has the unpointed page titles, so the gold is made with `tools/kaikki_gold.py` from the headword lines
(kaikki.org extract of the English Wiktionary, CC BY-SA, evaluation only), accent tag "Standard".

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 4,597 | 52.8% / 11.2% | 74.9% / 5.4% |
| **test** (one look) | 1,129 | 51.8% / 12.0% | **72.9% / 6.0%** |

espeak-ng has no voice. The gap between the two scores is notation: editors write zqapha `ɑː` or `aː`, put the schwa of a
cluster in or leave it out, and write a long last consonant (`tools/collapse_aii.py`).

Known gaps: `ḇ` as `v` or as a rounded vowel (`ܫܲܒܼܥܵܐ` ʃoʕɑː), long or short `e i o` before the last consonant, loans without the long consonant.
