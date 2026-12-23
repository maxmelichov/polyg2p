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
The stress exceptions are unmeasured.

## 2026-12-23: stress

Rules of М. Г. Усманова, *Грамматика башкирского языка* (2006), § 8 (altaica.ru), which replace the ones taken over from Tatar. Unstressed: the predicate endings
-мын, -һың and -быҙ (`уҡыусымын` uqɯwsˈɯmɯn, `ҡунаҡбыҙ` qunˈɑqbɯð; after a vowel -быҙ is also "our" and stays stressed), -дыр and -лыр "probably" (`килгәндер`), -дай "like"
(`һиндәй`). First syllable: the question words `нисә`, `күпме`, `ҡайһыһы`. Loans keep their stress: `химия`, `алгебра`, -ика. Not written: -лай and -тай, which are also
the ends of verbs and stems (`эшләй`, `Ҡытай`), and the imperative of the second person (`һөйлә`), which looks like other forms.
The gold has no stress marks: dev 88.1% before and after.
