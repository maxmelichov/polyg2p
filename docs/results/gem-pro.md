# Proto-Germanic (`gem-pro`)

Rule file. Reads the usual reconstruction notation (`*gastiz`, `*hlaibaz`, `*þrinhwaną`); the sounds are those of the article
[Proto-Germanic language](https://en.wikipedia.org/wiki/Proto-Germanic_language), the notation and the stress those of Wiktionary's
[entry guidelines](https://en.wiktionary.org/wiki/Wiktionary:Proto-Germanic_entry_guidelines): b d g are β ð ɣ between vowels and stops after a nasal or
doubled, ē ō are ɛː ɔː, a circumflex is an overlong vowel (`ɔːː`), a hook a nasal one. Stress on the root.

Gold: the IPA of the Wiktionary entries (kaikki.org extract, 4 651 words, CC BY-SA, evaluation only), an agreement score
with another reading of the same reconstruction.

| 2026-12-22 | dev (3 742) | test (909) |
|---|---|---|
| word accuracy / PER | 92.2% / 1.4% | 93.1% / 1.3% |
| stress | 97.9% | 98.8% |

What is left is mostly notation in single entries (a for ɑ, d for ð). Compounds of two nouns get no second stress.
Numbers are not read. espeak-ng has no Proto-Germanic voice.

The test part was scored once, at commit 6d3ceaf. Changed since: a hyphen between morphemes is silent (no word of the lists has one) and the
header; dev is the same.
