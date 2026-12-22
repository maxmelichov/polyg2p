# Proto-Germanic (`gem-pro`)

Rule file. Reads the reconstruction notation of the handbooks (`*gastiz`, `*hlaibaz`, `*þrinhwaną`); the sounds are those of
D. Ringe, *From Proto-Indo-European to Proto-Germanic*: b d g are β ð ɣ between vowels and stops after a nasal or
doubled, ē ō are ɛː ɔː, a circumflex is an overlong vowel (`ɔːː`), a hook a nasal one. Stress on the root.

Gold: the IPA of the Wiktionary entries (kaikki.org extract, 4 651 words, CC BY-SA, evaluation only), an agreement score
with another reading of the same handbooks.

| 2026-12-22 | dev (3 742) | test (909) |
|---|---|---|
| word accuracy / PER | 92.1% / 1.4% | 93.1% / 1.3% |
| stress | 97.9% | 98.8% |

What is left is mostly notation in single entries (a for ɑ, d for ð). Compounds of two nouns get no second stress.
Numbers are not read: the compound numerals are not reconstructed.
