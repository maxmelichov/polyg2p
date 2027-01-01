# Licensing

The code is Apache-2.0. The bundled data is Apache-2.0, MIT, BSD-style, CC BY, Open Government Data License 1.0 of Taiwan (the Hakka word lists) or public domain (CC0); every source and its notice is
in `NOTICE`, which ships with the wheel. CC BY and the Taiwanese licence ask for attribution: keep `NOTICE` when you redistribute the package.

The German, Italian, Ukrainian, Dutch, Swedish and Portuguese lexicons come
from Wiktionary. Its share-alike license does not fit an Apache package, so
they are an optional pack that the wheel leaves out. Without them every
language still works from its rules and hand-written tables, at the "polyg2p"
accuracy in the [table](built-in-languages.md#accuracy-and-speed).

**Users in Ukraine:** `data/uk_holoskevych_forms.tsv` (word forms and stress from Holoskevych's dictionary, Kharkiv 1929) is public domain in the United States
and the European Union by our reading, but probably protected in Ukraine until the end of 2059. It can be emptied before a build; [data files](data-files.md#counts-from-other-dictionaries) says more.

[docs/data-files.md](data-files.md#facts-taken-from-other-sources) says what a few small tables took from Wiktionary and Britfone, and how to leave it out.

The dictionary for Japanese is a separate download under a modified BSD licence ([data files](data-files.md)).

The evaluation scripts call espeak-ng through `phonemizer`, which is GPL. They
are development tools, not part of the package.
