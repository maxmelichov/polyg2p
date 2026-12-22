# Bashkir (`ba`)

Rule file `data/rules/ba.rules`: standard Bashkir in Cyrillic. The letters for `q ʁ θ ð h ŋ` are in the spelling. The file adds
the front or back reading of е ю я, `w` for у ү в, the allophones of back words (`ɫ ʂ ʐ`), `β` between vowels, `ɢ` after `ŋ`,
final devoicing, and stress: final, but before the question particle, person endings after a consonant and the negation.
Vowels: и у ү = `i u y`, the near-close е ы о ө = `ɪ ɯ ʊ ʏ`.

Gold: WikiPron `bak_cyrl_broad` + `bak_cyrl_narrow` (CC BY-SA, evaluation only), 2026-12-22.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER | espeak-ng `ba` lang acc / PER |
|---|---|---|---|---|
| dev | 1 860 | 66.8% / 10.6% | 88.1% / 3.1% | 22.7% / 25.9% |
| test | 428 | 68.9% / 10.2% | 88.6% / 2.9% | 20.3% / 27.2% |

The fold (`tools/collapse_ba.py`): ɑ/a, ɾ/r, ʲ ʰ, ү as ʏ or ɵ, и as e, double consonants. The gold has no stress marks.

Known gaps: Russian loans are read with Bashkir vowels and final stress (`почтальон`, `мобиль`); compounds of a front and a back part.
The stress exceptions follow the section on stress in Wikipedia "Tatar language" and are unmeasured.
