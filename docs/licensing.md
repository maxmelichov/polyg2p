# Licensing

The code is Apache-2.0. The bundled data has its own licences: the credits are in `licenses/NOTICE`, with the licence texts beside it, and the folder ships with the
wheel. Most of these licences ask for attribution: keep the folder `licenses` when you redistribute the package.
The package metadata says `Apache-2.0 AND LicenseRef-Bundled-Data`: the second name stands for the licences of the bundled data listed in `licenses/NOTICE`.

**The large share-alike lexicons are not in the wheel.** The German, Italian, Ukrainian, Dutch, Swedish and Portuguese lexicons come from Wiktionary, and its licence does not fit an
Apache package, so they are an optional pack. Without them every language still works from its rules and tables, at the "polyg2p" accuracy in the
[table](built-in-languages.md#accuracy-and-speed). [Data files](data-files.md) names the other optional files and their licences.

**Counts over Wiktionary.** A few small tables in the library hold counts of word endings and word starts taken from Wiktionary (CC BY-SA), no words with their
transcriptions. [Data files](data-files.md#facts-taken-from-other-sources) lists them, and the single readings that rest on one share-alike or copyleft source, and says how to leave
them out.

The dictionary for Japanese is a separate download under a modified BSD licence ([data files](data-files.md)).

`tools/espeak_compat.py` calls espeak-ng through `phonemizer`; both are GPL. It is a development tool, not part of the package.
