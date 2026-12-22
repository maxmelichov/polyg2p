# Southern Altai (`alt`)

Rule file `data/rules/alt.rules`: Cyrillic, from the published phoneme table; к г are `q ɣ` in back-vowel words, ј is `dʲ`, doubled vowels
are long, stress is final.

Gold: the 53 Southern Altai words of Wiktionary with a transcription (Wiktextract dump, CC BY-SA, evaluation only), 2026-12-22:
**indicative** only. espeak-ng has no voice.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 40 | 52.5% / 15.8% | 100.0% / 0.0% |
| test | 13 | 30.8% / 22.7% | 92.3% / 3.0% |

The fold merges lax vowels (`ɪ ʏ ʊ ɐ`) that part of the entries write. Not measured: stress (one marked word), the numbers, `ɣ` for г in
back words (no such word in the dev set), and Russian loans, which are read by the Altai rules.
