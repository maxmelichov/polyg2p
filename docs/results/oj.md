# Ojibwe (`oj`)

Southwestern Ojibwe in the Fiero double-vowel spelling. b d ɡ d͡ʒ z ʒ lenis, p t k t͡ʃ s ʃ fortis; a ʌ, i ɪ, long vowels aː iː oː eː. Nasal vowels from nh and from n before s, z, sh, zh, y. Stress is computed by feet: strong vowels get at least secondary stress, the third foot from the end the primary one.

Notation (`tools/collapse_oj.py`): fortis stops as aspirated or long, quality of a / aa.

Numbers: Southwestern forms (midaaswi ashi-bezhig, ningodwaak). Forms above 2,000 with "daching" should be checked by a speaker. Syllabics are not read: the letters do not separate the fortis and lenis rows.

Sources: Wikipedia (Ojibwe phonology); number words from general knowledge. Further reading (not consulted): Nichols & Nyholm, A
Concise Dictionary of Minnesota Ojibwe (1995); Valentine, Nishnaabemwin Reference Grammar (2001).

## Scores

Gold: oji_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 104 | polyg2p | 34.6% / 14.1% | 86.5% / 2.7% |
| test | 32 | polyg2p | 28.1% / 19.6% | 75.0% / 6.2% |
