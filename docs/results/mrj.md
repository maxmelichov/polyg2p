# Hill Mari (`mrj`)

Rule file `data/rules/mrj.rules`, built on `mhr.rules`. Variety: the Western literary language, Cyrillic: ӓ [æ], ӹ [ə̈] (a front
schwa), ы [ə], ц and ч kept apart, `нг` is [ŋɡ] before a vowel and [ŋ] elsewhere, я is [æ] next to a front vowel, stress on the
last syllable but one.
The stress rule is Саваткова's (2002), quoted by Zhornik and Rozhanskiy, Linguistica Uralica 2021/3: fixed on the last syllable but one; particles,
compounds and Russian loans are exceptions, and words like full, reduced, full vowel allow the first syllable too.
Sources: Wikipedia "Mari language", "Hill Mari language"; Chan, Numeral Systems (number words, data by A. Künnap).
Gold: Wiktionary transcriptions (`wikt_mrj`), 139 words; espeak-ng has no Mari voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 109 | polyg2p | 99.1% | 0.2% | 99.1% | 0.2% |
| test (one look) | 30 | polyg2p | 100.0% | 0.0% | 100.0% | 0.0% |

Stress on dev: 96.3 % of 108 words. The scores ignore the diaeresis of [ə̈].
To check by a speaker: `нг` at the end of a syllable, the tens 60 to 90, the stress of words with a reduced vowel in the penult.
