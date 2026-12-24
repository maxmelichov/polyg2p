# Tlingit (`tli`)

Coastal (Alaskan) spelling; the Canadian letters khʼ xh gh and accents are read too. Tones after the syllable: ˥ with an acute, else ˩. Final stops are plain, as measured by Maddieson et al. 2001 according to Wikipedia (part of the gold has them aspirated). A period between letters is the glottal stop.

Notation (`tools/collapse_tli.py`): back aa, accents against tone letters (low tone not compared), ʌ/a, ɪ/i, ʊ/u, final aspiration, first ʔ, rounding before u.

aa is ɒː after the uvular consonants (French Wikipedia). No entry of the list writes this sound, so the score neither confirms it nor counts it: with ɒ = a 90.4% / 2.6% of the 73 development words at hand
on 2026-12-23, without that pair 87.7% / 3.5%. Numbers: J. Crippen in Chan's "Numeral Systems of the World's Languages" (Numeralbank copy). He
describes two ways of counting: by twenties (40 `déix̱ ḵáa`) and, among younger speakers, by tens. The file counts by tens: 30 `násʼk jinkaat` is his, 40 to 90
follow it. Zero is tléil "no, none".

Sources: Wikipedia (Tlingit language, final stops after Maddieson, Smith & Bessell 2001), J. Crippen in Chan's "Numeral Systems of
the World's Languages" (Numeralbank copy), Wiktionary.

## Scores

Gold: tli_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 144 | polyg2p | 34.0% / 71.9% | 95.1% / 3.8% |
| test | 36 | polyg2p | 33.3% / 63.3% | 91.7% / 3.7% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
