# Old East Slavic (`orv`)

Rule file `data/rules/orv.rules`, no lexicon. One stage is written, the literary language of the 11th-12th century: yers `ʊ ɪ` still
pronounced, nasals already `ʲa` and `u`, `ʲeː` for ѣ, `ɯ` for ꙑ, consonants palatalized before front vowels, `ʑ ɕ tɕ ɕtɕ tsʲ`.
Manuscript letter shapes, superscript letters and accents are read; the commonest sacred names under a titlo are expanded.

Source: Wikipedia "Old East Slavic"; numerals from Wiktionary's list.

| WikiPron `orv_cyrl_broad`, uniform | n | word acc | PER |
|---|---|---|---|
| dev (2026-12-22) | 484 | 93.4% | 1.3% |
| test, scored once | 126 | 95.2% | 0.8% |

Broad fold only. The gold lists three reconstructed stages for most words (before, during and after the loss of the nasals and
the yers); a word counts when ours is one of them. Most differences are `oː`, the later close o of some stems, which the
spelling does not show.

Not written: the accent (not marked in the texts, no agreed reconstruction for all words). No espeak-ng voice.

Scored once, before commit 09b9585. Changed since (dev 93.4% -> 93.4%): titlo and superscript letters, and ѵ (in that commit already;
source: Wikipedia "Early Cyrillic alphabet"); a made-up word for minus removed.
