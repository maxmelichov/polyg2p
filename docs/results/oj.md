# Ojibwe (`oj`)

Southwestern Ojibwe in the Fiero double-vowel spelling. b d ɡ d͡ʒ z ʒ lenis, p t k t͡ʃ s ʃ fortis; a ʌ, i ɪ, long vowels aː iː oː eː. Nasal vowels from nh and from n before s, z, sh, zh, y. Stress is computed by feet: strong vowels get at least secondary stress, the third foot from the end the primary one.

Notation (`tools/collapse_oj.py`): fortis stops as aspirated or long, quality of a / aa.

Sources: Wikipedia (Ojibwe phonology).

Numbers: Wikipedia "Ojibwe grammar", section Counting, the Wiktionary number module and Chan's "Numeral Systems of the World's Languages"
(Numeralbank copy), "Ottawa" and "Northwestern Ojibwa"; ashi before the unit; from 11,000 on X daso-midaaswaak as in midaaswaak
daso-midaaswaak 10⁶ of the module.

## Scores

Gold: oji_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 104 | polyg2p | 34.6% / 14.1% | 86.5% / 2.7% |
| test | 32 | polyg2p | 28.1% / 19.6% | 75.0% / 6.2% |

## Known gaps

* Thousands from 2,000 to 10,000 with niizhing, nising … midaaswaak need a speaker's check; the Wikipedia table has niishtanaak 2000, midaasimidanaak 10,000.

Syllabics (`ᐊᓂᔑᓈᐯ`) are read too, eastern and western finals, w dot before or after ([Ojibwe writing systems](https://en.wikipedia.org/wiki/Ojibwe_writing_systems)). They do not show the strong
consonants unless `ᐦ` is written before them, nor vowel length without the dot: `ᐊᓂᔑᓈᐯ` comes out with ʒ, the Latin spelling `anishinaabe` with ʃ. The score is for the Latin spelling.
