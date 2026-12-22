# Old Javanese (`kaw`)

Rule file for the scholarly transliteration (P. J. Zoetmulder, *Old Javanese-English Dictionary*). Vowel length, the
aspirates and ś ṣ of Sanskrit words are spelling only; ḍ ṭ are retroflex, ĕ is ə, ṅ is ŋ. The stress (penult, not on ə) is
taken from Modern Javanese and is not measured. Numbers with likur (21 to 29) and salawe (25).

Gold: WikiPron `kaw_latn_broad` and the kaikki.org extract (1 015 words). `tools/collapse_kaw.py` folds two habits of
single transcribers (ʊ ɪ in closed syllables, plain d t for ḍ ṭ).

| 2026-12-22 | dev (821) | test (194) |
|---|---|---|
| broad, word accuracy / PER | 83.6% / 4.0% | 83.0% / 3.8% |
| with the folds | 94.6% / 1.5% | 94.3% / 1.6% |
