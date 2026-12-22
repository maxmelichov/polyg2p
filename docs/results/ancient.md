# Ancient and reconstructed languages

Nobody can record these languages, so the output is always a scholarly reconstruction. This page says whose, for the rule files
without a usable gold list (`status = unmeasured`): they were checked on sample texts and for unread letters, not scored. The measured ones have their own pages: [grc](grc.md), [gem-pro](gem-pro.md), [okm](okm.md),
[poz-pro](poz-pro.md), [kaw](kaw.md), [dlm](dlm.md), [ett](ett.md).

Where nothing is known about the place of the accent, no stress mark is written; where the mark is an assumption, the table says so.

| code | language | input | reconstruction | stress | numbers |
|---|---|---|---|---|---|
| `sux` | Sumerian | transliteration, ATF | Jagersma 2010: b d g voiceless plain, p t k aspirated | last syllable (Jagersma, disputed) | yes, sexagesimal |
| `hit` | Hittite | sign-by-sign or bound transcription | Melchert 1994, Kloekhorst 2008: double stops long, single ones lenis | first long vowel, else first (assumption) | no |
| `xlu` | Luwian | as Hittite | Melchert 1993 | as Hittite | no |
| `xcl` | Classical Armenian | Armenian script | Godel 1975, Schmitt 2007 | last syllable | yes |
| `gmy` | Mycenaean Greek | Linear B, transliteration | Ventris and Chadwick 1973; 49 words with their Greek form, others as written | only in those words | no |
| `osc` | Oscan | native and Latin alphabet, transliteration | Buck 1928, Wallace 2007 | first syllable | no |
| `xum` | Umbrian | native and Latin alphabet, transliteration | Buck 1928, Wallace 2007 | first syllable | no |
| `itc-ola` | Old Latin | Latin | Weiss 2009, Allen *Vox Latina* | first syllable | no |
| `xld` | Lydian | Lydian alphabet, transliteration | Gusmani 1964 and later | Eichner 1986, else first (assumption) | no |
| `xlc` | Lycian | Lycian alphabet, transliteration | Melchert 2004 | not written | no |
| `xtg` | Gaulish | Latin letters, transliteration | Lambert 2003, Delamarre 2003 | not written | no |
| `peo` | Old Persian | transcription; cuneiform for 37 words, else sign by sign | Kent 1953, Skjærvø | heavy penult, else antepenult (assumption) | no |
| `ae` | Avestan | Avestan script, transliteration | Hoffmann and Forssman 2004 | not written | no |
| `pal` | Middle Persian | MacKenzie's transcription | MacKenzie 1971 | last syllable | yes |
| `xbc` | Bactrian | Greek script with ϸ | Gholami 2010, Sims-Williams | not written | no |
| `sog` | Sogdian | normalised transcription | Sims-Williams 1989, Gharib 1995 | first long vowel, else last | no |
| `txb` | Tocharian B | transliteration | Adams 2013, Krause and Thomas 1960 | second syllable, first in words of two | yes |
| `xto` | Tocharian A | transliteration | Krause and Thomas 1960 | not written | no |
| `pgd` | Gandhari | transliteration | Brough 1962, Baums and Glass | not written | no |
| `ojp` | Old Japanese | transcription with index vowels | Miyake 2003 | not written | no |
| `cmg` | Classical Mongolian | Mongolian script, Poppe's transliteration | Poppe 1954 | first syllable | yes |
| `emy` | Classic Maya | transcription, sign transliteration | Kettunen and Helmke 2020 | last syllable | no |
| `gmq-pro` | Proto-Norse | Elder Futhark, transliteration | Antonsen 1975, Krause 1971 | first syllable | no |
| `non-runr` | Old Norse | Younger Futhark, transliteration | formula words after the Scandinavian Runic-text Database, others rune by rune | first syllable | no |
| `ine-pro` | Proto-Indo-European | reconstruction | *h₁ *h₂ *h₃ as [h x ɣʷ], between consonants [ə ɐ ɵ] (Rasmussen) | written accent | no |
| `sla-pro` | Proto-Slavic | reconstruction | Schenker 1993, Derksen 2008 | written accent | no |
| `sem-pro` | Proto-Semitic | reconstruction | Kogan 2011 for the emphatics (ejectives), traditional plain sibilants | heavy penult, else antepenult | no |
| `bnt-pro` | Proto-Bantu | reconstruction with seven vowels | Hyman 2003, Meeussen | tone ˥ ˩, no stress | no |
| `map-pro` | Proto-Austronesian | Blust's notation | Blust 2013 | penult, not on ə (assumption) | no |
| `urj-pro` | Proto-Uralic | reconstruction | Sammallahti 1988, Janhunen 1981, Zhivlov | first syllable | no |
| `cel-pro` | Proto-Celtic | reconstruction | Matasović 2009 | not written | no |
| `trk-pro` | Proto-Turkic | reconstruction | Clauson 1972, Róna-Tas 1998 | not written | no |
| `urj-fin-pro` | Proto-Finnic | reconstruction | Kallio 2007 | first syllable | no |

Four of them have a short list of Wiktionary transcriptions (kaikki.org, CC BY-SA, evaluation only). With fewer than 50 test words these
are indications, not scores (`status = indicative`). Word accuracy / phone error rate, 2026-12-22; "folded" uses `tools/collapse_<code>.py`:

| code | dev | dev, folded | test | test, folded | what the list is |
|---|---|---|---|---|---|
| `ae` | 91.8% / 4.2% (73) | same | 81.0% / 11.8% (21) | same | words in Avestan script; the Devanagari rows left out |
| `xbc` | 38.7% / 21.4% (119) | 59.7% / 11.5% | 44.8% / 18.5% (29) | 72.4% / 6.2% | half are names on coins; ā and ɡ or ɣ are not in the script |
| `map-pro` | 74.3% / 6.3% (140) | 92.9% / 1.7% | 75.0% / 7.6% (32) | 90.6% / 3.8% | reconstructions; palatals in another notation |
| `gmy` | 1.8% / 50.4% (57) | 91.2% / 7.2% | 0.0% / 55.0% (18) | 83.3% / 12.5% | the sign list with vowel length left open, no words |

The lists of the other languages have 1 to 14 entries. They were read, not scored: Tocharian B agrees (4 of 4 seen), Proto-Norse and
Classic Maya agree up to vowel length and notation; the Sogdian, Oscan and Middle Persian ones are mostly in scripts or
transliterations the files do not read.

Transliterations: determinatives (`{d}`, raised letters) and sign indices (`e₂`, `e2`) are silent, hyphens between signs join them,
editorial brackets are ignored. Cuneiform signs themselves are not read (except Old Persian).

Not covered: Middle Chinese (`ltc`) and Old Chinese (`och`) need a dictionary of characters. The rhyme-book positions of
nk2028/tshet-uinh-data are CC0 and would do for Middle Chinese; no openly licensed list was found for Old Chinese. Ugaritic,
Phoenician and Khitan are not written with vowels or not deciphered. Old Mon and Old Burmese are missing for want of a description
that could be followed letter by letter.
