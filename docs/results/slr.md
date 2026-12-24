# Salar (`slr`)

Rule file `data/rules/slr.rules`: the Turkic-based Latin spelling used on Wiktionary and online (Salar has no official script), from the
published phoneme tables. Word-initial b d g are `p t k`, initial p t k ç aspirated, final q k are `χ x`, a syllable-final t is
preaspirated, stress is final.

Gold: WikiPron `slr_latn_broad` + `slr_latn_narrow` (CC BY-SA, evaluation only), 2026-12-22. espeak-ng has no voice.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 675 | 65.3% / 10.8% | 80.4% / 5.2% |
| test | 198 | 55.1% / 14.6% | 72.7% / 8.5% |

The gold mixes field transcriptions of several dialects and authors (beş `peɕ peʃ pæʃ`); any of them counts. The fold drops aspiration and length,
which only some authors write, and reads `ʝ` as the affricate `d͡ʑ` of the phoneme table.

Known gaps: medial d and g vary between voiced and voiceless; the pinyin-based spelling of the Mengda dialect is not read. The words for ordinals
and decimals were not found in the sources, so ordinals are not read.

2026-12-23: the development errors were read again (91 of 475 words of the seen part); no rule was changed. About ten entries give only the stem of a verb for its infinitive (`solağusı` sola,
`dadığusı`), a dozen write a voiced b d g at the start or a voiceless one inside where most write the opposite (`bel`, `baldur`), nine have u for ü, and the suffix -qusı -güsi after a
voiceless consonant is q k in half of the entries and ʁ ɣ in the other half (`basqusı`, `daşqusı`). None of these follows from the spelling or a published rule.
