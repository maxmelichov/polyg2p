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

Known gaps: ü ö are unrounded in part of the villages.

## 2026-12-23: rounded ı, trilled rr

ı is u after a rounded vowel, next to m and before -lm- -rm- (`toqımaq` toqumˈaq, `basılmaq` basulmˈaq): not in a published description, but in most entries with these letters around
it, and it holds on the third of the words that was kept unseen. A double r is a trill (`qurruq`), a single one a tap. üö is the diphthong yːø̯ (`hü̂öl`).

The header names the WikiPron lists of the same entries (`klj_latn_broad klj_latn_narrow`). The fold was meant to take half length for length and lost it, because the evaluator drops ˑ first;
`collapse_marks` of a fold now sees such marks, and with them ı and i are told apart, which the older lang scores could not do.

| dev, 762 words | broad acc / PER | lang acc / PER |
|---|---|---|
| before, old fold | 47.8% / 14.4% | 79.1% / 5.1% |
| rules before, fold of today | 47.8% / 14.4% | 80.7% / 4.5% |
| after | 48.3% / 14.1% | 83.6% / 3.8% |

On the unseen third: 83.1% before, 86.7% after (fold of today).
