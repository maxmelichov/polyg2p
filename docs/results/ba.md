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

Known gaps: compounds of a front and a back part.
The stress exceptions are unmeasured.

## 2026-12-23: stress

Rules of М. Г. Усманова, *Грамматика башкирского языка* (2006), § 8 (altaica.ru), which replace the ones taken over from Tatar. Unstressed: the predicate endings
-мын, -һың and -быҙ (`уҡыусымын` uqɯwsˈɯmɯn, `ҡунаҡбыҙ` qunˈɑqbɯð; after a vowel -быҙ is also "our" and stays stressed), -дыр and -лыр "probably" (`килгәндер`), -дай "like"
(`һиндәй`). First syllable: the question words `нисә`, `күпме`, `ҡайһыһы`. Loans keep their stress: `химия`, `алгебра`, -ика. Not written: -лай and -тай, which are also
the ends of verbs and stems (`эшләй`, `Ҡытай`), and the imperative of the second person (`һөйлә`), which looks like other forms.
The gold has no stress marks: dev 88.1% before and after.

## 2026-12-23: Russian loans

A Russian loan is read as in Russian: `проблема` prɑblʲˈemɑ, `вагон` vɑɡˈon, `почтальон` pɑtɕtɑlʲˈon (it was `pʊtɕtɑɫˈʊn`). Usmanova's grammar (§ 8) says that loans keep
their stress (химия, концерт, фонетика) and that в ц ч щ in them are the Russian sounds; that unstressed о е are а и follows from the Russian reading, and all loans of
the reference have it. A loan is known by ц щ ё, a cluster at the start, the endings -ль -ика -изм -ция -ист, в before о е и or a consonant, or by о beside vowels that
harmony rules out; words with ҡ ғ ҙ ҫ һ ә ө ү ң before that place are not loans. The stressed vowel is an о or е in the last closed syllable of the stem or before a last а
(not -ор: `телевизор`). ф is no longer a sign of a Russian word: it stands in Arabic ones too (`форсат`, `офоҡ`, `фекер`, which now have ʊ and ɪ). в before a voiceless
consonant is f (`Кавказ`).

| dev, 1,860 words | broad acc / PER | lang acc / PER |
|---|---|---|
| before | 66.8% / 10.6% | 88.1% / 3.1% |
| rules before, fold of today | 66.8% / 10.6% | 88.7% / 3.0% |
| after | 67.5% / 10.1% | 90.0% / 2.4% |

On the third that was kept unseen: 90.2% before, 91.0% after (fold of today). б is β also between й and a vowel (`әйбер`): 5 of 5 words of the seen part.
The fold now drops the onglide of и after ҡ ғ х (`ҡибла` qɨ̯iblä), a narrow detail of one transcriber. What is left is mostly the transcribers: у written o in about a fifth of the first syllables (`ҡунаҡ`,
`юл`), и written ɪ, b or β between vowels, ʁ or ɢ. A stress on another syllable than the last (`школа` is right, `опера` is not) is not known.

`егерме` "twenty" is jɪɡɪrmˈɪ, and so in 21 to 29 (its -ме was taken for the question particle).
