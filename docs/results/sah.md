# Yakut (`sah`)

Rule file `data/rules/sah.rules`: standard Sakha in Cyrillic. Length and the diphthongs `ie yø ɯa uo` are in the spelling; дь нь =
`dʑ ɲ`, х ҕ = `χ ʁ`, р is `ɾ` and `r` at the end of a word, final stress.

Gold: WikiPron `sah_cyrl_broad` + `sah_cyrl_narrow` (CC BY-SA, evaluation only), 2026-12-22. espeak-ng has no voice.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 238 | 39.1% / 25.4% | 81.1% / 4.5% |
| test | 53 | 34.0% / 29.6% | 75.5% / 5.8% |

The gold mixes notations (ч as tʃ, c, cç; дь as dʑ, ɟ, ɟʝ; х as χ or q); the fold is in `tools/collapse_sah.py`. Nearly all the
remaining errors are Russian loans and names, whose stressed vowel is long or a diphthong in speech (том `tuom`,
вирус `viːrus`); the spelling does not show the stress.

Known gaps: the stress of those loans where the ending does not tell it (`Украина`, `Арктика`); the nasal glide written й, except in ийэ, тыйыс, куйаас (Sakha Wikipedia "Саха тыла").

## 2026-12-23: the stressed vowel of Russian loans

It is long, о and е are the diphthongs уо and иэ: `код` kˈuod, `студент` studiˈent, `вирус` viːɾˈus, `республика` ɾespuːblikˈa, `союзтара` sojyːstaɾˈa. The spelling of the older loans shows the same
(`остуол`, `миэбэл`, `биэрэс`, `сурунаал`, all in the reference), and all the later loans of the reference have it; no grammar that states it was opened. The stressed vowel is guessed:
before -ика, -ия, -ус, -ович, -скай, -най and an unstressed -ор; else in the last closed syllable of the stem, before a last -а, or a last -о. ю is said with ү, з before т is s.
A loan is known by в ж з ф ц ш щ е ё ю я, a cluster or р at the start, б г д at the end, -ика, -скай.

The fold: ч written c͡ç was meant to be folded and was not (the sign was typed in another Unicode form), and the offglide of уо (u͡ɔɐ̯), which only narrow entries write.

| dev, 238 words | broad acc / PER | lang acc / PER |
|---|---|---|
| before | 39.1% / 25.4% | 81.1% / 4.5% |
| rules before, fold of today | 39.1% / 25.4% | 83.2% / 3.8% |
| after | 42.0% / 23.2% | 93.3% / 1.6% |
On the third that was kept unseen: 85.5% before, 88.4% after (today's fold).
