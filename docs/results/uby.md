# Ubykh (`uby`)

Rule file `data/rules/uby.rules`. Ubykh is extinct (1992) and never had a standard spelling. The file reads the Cyrillic alphabet used by
Wiktionary, built on the Abkhaz one: ь palatal, ә labialised, ' pharyngealised (ҟ'ә `qˤʷʼ`), plain к п т ejective, қ ԥ ҭ aspirated. All 84
consonants are covered; у и are `w j` with the `ə` the syllable needs. The Latin practical orthography of Fenwick is not read.

Not written and not described in the sources: stress. The file puts it on a closed last syllable, else on the last but one, a guess
from Circassian. Russian and Turkish loans with full `u i` come out as `əw əj`.

Numerals (base 20) from E. Chan's survey; 101-999 with a remainder are built after the pattern of 21-99 (…ала …ала). No words for the decimal
point, % and currencies.

Sources: Wikipedia "Ubykh phonology", "Ubykh language"; Wiktionary, "Ubykh transliteration" (letter table).

WikiPron `uby_cyrl_narrow`, split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 1060 | 68.9% | 6.9% | 91.5% | 2.2% |
| **test** | 257 | **73.5%** | 6.2% | **91.8%** | 2.5% |

The lang score folds the order of the marks (`kʼʲ`~`kʲʼ`), the aspiration of the affricates and the openness of `e o`.
