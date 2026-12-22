# Khalaj (`klj`)

Rule file `data/rules/klj.rules`: the Turkic language of central Iran, in the Latin spelling Wiktionary uses for it (Azerbaijani letters, a
circumflex for a long vowel); speakers have no standard script. Long â is `ɒː`, îe ûo are falling diphthongs, stress is final
except in the words for here, there, where, what.

Gold: `wikt_klj` (Wiktionary transcriptions, CC BY-SA, evaluation only), 2026-12-22. espeak-ng has no voice.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER | stress |
|---|---|---|---|---|
| dev | 772 | 47.7% / 14.5% | 78.9% / 5.2% | 82.1% of 173 |
| test | 182 | 40.7% / 16.7% | 75.3% / 5.6% | 77.5% of 40 |

The gold is narrow field transcription from several villages. The fold drops the lax and low vowel shades and half length; it also merges ı with
i, because the evaluator removes the mark of `ɪ̈`, so the lang score does not show whether those two are right.

Known gaps: ı is rounded after some consonants (`toʁulmaq`), ü ö are unrounded in part of the villages.
