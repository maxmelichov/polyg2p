# Old Javanese (`kaw`)

Rule file for the scholarly transliteration. Read from [Old Javanese](https://en.wikipedia.org/wiki/Old_Javanese): vowel length, the
aspirates and ś ṣ of Sanskrit words are spelling only; ḍ ṭ are retroflex, ĕ is ə, ṅ is ŋ. ḥ ṃ ṛ ḷ ö follow Wiktionary's transcriptions. The
stress (penult, not on ə) is on no page that was opened: an assumption from Modern Javanese, not measured.

Numbers: 1 to 10 from [Javanese numerals](https://en.wikipedia.org/wiki/Javanese_numerals#Old_Javanese_numerals), the teens, 20, likur (21 to 29), salawé (25), satus, wwaluṅ atus (800),
sewu and iwu from Wiktionary's entries. The tens from 30, the other hundreds and the thousands are built on those patterns and are not attested on a
page that was opened: a specialist should check them.

Gold: WikiPron `kaw_latn_broad` and the kaikki.org extract (1 015 words). `tools/collapse_kaw.py` folds two habits of
single transcribers (ʊ ɪ in closed syllables, plain d t for ḍ ṭ).

| 2026-12-22 | dev (821) | test (194) |
|---|---|---|
| broad, word accuracy / PER | 83.6% / 4.0% | 83.0% / 3.8% |
| with the folds | 94.6% / 1.5% | 94.3% / 1.6% |

The test part was scored once, at commit 6d3ceaf. Changed since: number words, header and the stress (now on the last syllable after ə, as said above; the scores do not count stress). The WikiPron part of
dev is the same. espeak-ng has no voice for it.
