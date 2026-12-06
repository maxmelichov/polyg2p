# Arabic and Levantine Arabic

Arabic is written without most of its vowels, so polyg2p reads it in two steps:

1. A small character tagger restores the vowel marks (fatha, kasra, damma, sukun, tanwin) and shadda.
   It is the same encoder as the other context models (`src/tagger.rs`), trained by `tools/train_ar.py`.
   Marks the writer already wrote are kept (a few closed-class words read from a table, below, override
   them).
2. Rules (`src/ar.rs`) turn the vowelled text into IPA: the article and sun letters, hamza, the
   long-vowel letters, tāʾ marbūṭa, gemination, stress, and the sound changes of each variety.

Without a tagger file the rules still run, but on bare text they can only read the consonants and
long vowels, so the output is poor (10.1% word accuracy on WikiPron Arabic, 28.0% CER on SHAMS dev).

## Codes

| Code | Variety | qāf | ث ذ | ج | -a / -e |
|---|---|---|---|---|---|
| `ar` | Modern Standard Arabic (pausal reading: no case endings; article al-) | q | θ ð | dʒ | a |
| `ar-lev` (`apc`) | Levantine, generic | ʔ | θ ð | dʒ | e |
| `ar-lb` | Lebanese | ʔ | t d | ʒ | e |
| `ar-sy` | Syrian | ʔ | t d | ʒ | e |
| `ar-jo` (`ajp`) | Jordanian | q | θ ð | dʒ | a |
| `ar-ps` | Palestinian, urban | q | θ ð | dʒ | e |
| `ar-ps-rural` | Palestinian, rural | k | θ ð | dʒ | a |

Where the column says e, tāʾ marbūṭa is still -a after emphatics, gutturals and r. The colloquial
codes also apply: ay → ē before a consonant (bēt), kasra + يْ / damma + وْ → ē / ō,
no word-initial glottal stop (except ʾinnu), final long vowels shortened in words of more than one
syllable, the article vowel dropped after a vowel (fi l-bēt), short fi- before pronouns, -an on a
list of adverbs (ṭabʿan, masalan), and a few closed-class words read from a table (ana, inta,
hiyye, huwwe, kull, kānet). MSA reads a short table of words whose final vowel belongs to the word
(huwa, hiya, hāḏā, allaḏī, allatī, ʔallāh).

Numbers are read as words (Levantine or MSA forms), also written with Arabic-Indic digits (٢٥).

## Data files

| File | Trained on | License | In the wheel |
|---|---|---|---|
| `ar-msa.g2p` | 400k pausal sentences from Abdou/arabic-tashkeel-dataset. The dataset says MIT, but that covers the collection: its sources include Tashkeela (GPLv2), Wikipedia (CC BY-SA, diacritized by GPT-4o mini) and Shamela library pages (rights unclear) | GPLv2 / CC BY-SA chain | no (optional pack) |
| `ar-lev.g2p` | Levanti (guymorlan/levanti, CC BY-SA 4.0): the 113k diacritized Palestinian sentences, plus 238k Levantine sentences labelled by the Levanti diacritizer (guymorlan/levanti_arabic2diacritics, CC BY-SA 4.0), plus 200k pausal MSA sentences | CC BY-SA 4.0 chain | no (optional pack) |

Each falls back to the other: MSA uses `ar-lev.g2p` (with its MSA tag) if `ar-msa.g2p` is missing,
and the dialects use `ar-msa.g2p` (also with the MSA tag) if `ar-lev.g2p` is missing.

Rebuild:

```console
uv run tools/ar_diac_data.py sources/levanti/levanti_v1.csv build-data/ar_lev.jsonl
uv run tools/ar_teacher_label.py sources/levanti/levanti_v1.csv build-data/ar_lev_teacher.jsonl
uv run tools/ar_diac_data.py sources/tashkeel/train-0000*.parquet build-data/ar_msa_pausal.jsonl --max 200000 --pausal
uv run tools/ar_diac_data.py sources/tashkeel/train-0000*.parquet build-data/ar_msa_pausal400.jsonl --max 400000 --pausal
uv run tools/train_ar.py build-data/ar_lev.jsonl,build-data/ar_lev_teacher.jsonl,build-data/ar_msa_pausal.jsonl \
    build-data/ar_lev_r2 --epochs 5 --d 384 --heads 6 --layers 6 --ff 1152 --eval-every 4000 --int8
uv run tools/train_ar.py build-data/ar_msa_pausal400.jsonl build-data/ar_msa_r2 --epochs 4 --d 256 --layers 6 --ff 768 --eval-every 4000 --int8
```

Each run writes `ar-diac.g2p` and `ar-diac-int8.g2p`; the int8 file (the one evaluated here) is renamed to
`ar-lev.g2p` / `ar-msa.g2p`. Training rows whose text is exactly a SHAMS sentence are dropped (the
filter is exact match; a normalized and substring check of all 1,300 SHAMS sentences against the four
training files found no overlap either).

## Results

### Levantine: SHAMS

[SHAMS](https://huggingface.co/datasets/shams-nlp/shams-leaderboard) has 1,300 Levantine utterances in
five varieties, with a DIN-31635 style transliteration. G2P is scored by character error rate after
the leaderboard's "neutral" normalization, with the official scorer code (`tools/shams_score.py`
converts polyg2p's IPA to the transliteration).

SHAMS is test-only, so it is split by `sha256(seg_id) % 5`: dev (278 utterances) was used to choose
the rules; test (1,022) was scored once ([test hygiene](test-hygiene.md)), logged in
`tests/locked/LOOKS.tsv`. The SHAMS file is not in the repository (`sources/` is not tracked), so it has
no row in `tests/locked/MANIFEST` and the two-looks guard does not cover it; the one-look rule is kept
by convention.

The test column was measured on the tree before a review round that fixed four bugs (words like
والد read as the article, the emphatic sun letters in the article sandhi, the MSA article, millions).
Those fixes moved dev from 13.11% to 13.13% (plain) and 9.95% to 9.96% (gold diacritics); test was
not scored again.

Neutral CER, lower is better. The other systems are the leaderboard's own prediction files, scored on
the same split with the same code:

| System | Input | dev (278) | test (1,022) |
|---|---|---|---|
| polyg2p `ar-lev.g2p` (10 MB, int8) + rules | plain text | 13.13% | **13.21%** |
| polyg2p `ar-msa.g2p` only + rules | plain text | 19.50% | |
| polyg2p rules, no tagger file | plain text | 27.99% | |
| polyg2p rules | SHAMS gold diacritics | 9.96% | 10.04% |
| polyg2p rules | Levanti diacritizer output | 12.91% | 13.29% |
| Gemini 3.5 Flash | plain text | | 11.98% |
| Claude Opus 4.8 | plain text | | 12.09% |
| GPT-5.5 | plain text | | 12.19% |
| Levanti G2P | plain text | 20.29% | 20.81% |
| JAIS v2 8B | plain text | | 40.42% |

Per variety on test (plain text): Jordanian 13.2, Lebanese 14.5, Palestinian rural 12.5,
Palestinian urban 12.3, Syrian 13.5. Each row is read with its own variety code; reading every dev
row with the generic `ar-lev` gives 13.23% instead of 13.11% (measured before the review fixes).

The scorer maps polyg2p's ʒ to ǧ, as the gold writes ج in every variety, so the Lebanese and Syrian
ʒ is not checked by SHAMS.

polyg2p is about one CER point behind the large LLMs and 7.6 points ahead of the Levanti
transliterator. All 1,300 SHAMS sentences take 3.7 s on an Apple M-series CPU (about 9 ms of CPU
time per sentence, spread over several threads), model loading included.

### MSA: WikiPron

All 14,272 WikiPron Arabic headwords (undiacritized, uniform weight), compared after
`tools/collapse_ar.py`. These words were also the development set for the MSA choices (pausal
training text, the collapse, the article vowel), so there is no held-out MSA number:

| Configuration | word accuracy | PER |
|---|---|---|
| polyg2p with `ar-msa.g2p` (4.7 MB) | **53.1%** | 11.0% |
| polyg2p with only `ar-lev.g2p` (MSA tag) | 54.6% | 10.5% |
| polyg2p without a tagger file | 10.1% | 24.7% |
| espeak-ng | 42.4% | 14.9% |

A first MSA model trained on fully vowelled text (case endings included) reached 21.9%: WikiPron
writes citation forms, so the training text is made pausal (`--pausal`).

When both files are present, MSA uses `ar-msa.g2p`. Without `ar-lev.g2p` the dialects read through
`ar-msa.g2p` at 19.5% CER on SHAMS dev, against 13.1% with it.

## Limits

- The diacritics follow Levanti's convention, and the tagger cannot do better than its teacher:
  with Levanti's own diacritizer output in front of the same rules, SHAMS dev is 12.91% against
  our 13.13%.
- Lexical variation the spelling does not show (ʿala / ʿa, bass / bas, fi / fī) is a coin flip in the
  gold, and polyg2p takes the more frequent form.
- A loanword that starts like a proclitic plus the article (كالسيوم) is read with the article, since
  the marks cannot tell them apart.
- MSA in running text: only the closed-class words in the table keep their final vowel; other
  words are read in pause form.
- Numbers: 10⁹ and above stay as digits; the construct forms of thousands and hundreds are not used
  (3000 is ثلاثة آلاف read as tlāte ālāf); the percent and currency signs are not read in Arabic.
- Egyptian and Gulf Arabic are not covered.
