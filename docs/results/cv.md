# Chuvash (`cv`)

Rule file `data/rules/cv.rules`: literary Chuvash in Cyrillic. The spelling writes voiceless letters only; the file voices single
п т к с ш ҫ ч х between a vowel or sonorant and a vowel (аннепе `annebe`, хыпар `xɯˈbɑr`), except in words with Russian letters.
Reduced ӑ ӗ = `ə ɘ`. Stress: the last full vowel, else the first syllable. Latin ă ĕ ç typed for ӑ ӗ ҫ are read.

There is no WikiPron list; the reference is Wiktionary (Wiktextract, CC BY-SA, evaluation only), narrow and from several
hands. The shared list `wikt_cv` of the same source has a few more entries. 2026-12-22:

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER | stress | espeak-ng `cv` lang acc / PER | stress |
|---|---|---|---|---|---|---|
| dev | 135 | 17.0% / 34.5% | 80.0% / 5.5% | 91.2% of 113 | not measured | 40.7% |
| dev, `wikt_cv` | 146 | 21.9% / 34.0% | 81.5% / 5.4% | | | |
| test | 39 | 10.3% / 36.2% | 71.8% / 7.0% | 88.9% of 36 | 15.4% / 23.9% | 38.9% |

The broad score is low because the gold writes e as ɛ, o as ɔ, i as ɪ, ʃ as ʂ and marks palatal colouring; the fold is in
`tools/collapse_cv.py`.

Numbers: Unicode CLDR; the full forms (пиллӗк) are read, although before a noun the short form (пилӗк) is usual.
Known gaps: stress of Russian loans other than -ика, palatal colouring next to front vowels, ӗ said [e̞] in part of the entries (`ӗне`).

## 2026-12-23: Russian loans, palatal consonants

A voiced consonant in a Russian loan is voiceless at the end and before a voiceless one (`араб` ɑrˈɑp, `юбка` jupkˈɑ), и after ц is ɯ (`операци`), -изм has a
short vowel (`туризм` turˈizəm), words in -ика are read as loans, without the voicing between vowels and with their stress (`политика` polˈitikɑ); я ю after
a consonant mark it as palatal and have no j (`ням` nʲɑm). `б г д ж з` stand only in loans (en.wikipedia.org/wiki/Chuvash_language, "the voiced consonants
occurring in Russian are used in modern Russian-language loans"), so these rules do not touch native words.

The fold now takes ɾ for r, ʎ for l, c ɟ for k ɡ and a half-voiced consonant (s̬) for a voiced one: notation of single transcribers.
The list has grown to 302 development words (the Wiktionary category of today). A third of them was kept unseen while the rules were made.

| dev, 302 words | broad acc / PER | lang acc / PER |
|---|---|---|
| before | 26.8% / 32.0% | 74.8% / 7.1% |
| rules before, fold of today | 26.8% / 32.0% | 80.5% / 5.2% |
| after | 28.1% / 31.4% | 83.1% / 4.4% |
