# Data files

The wheel has everything it needs except Japanese, which reads through the Open JTalk dictionary (NAIST-jdic with Open JTalk's additions,
modified BSD; the notice is in `licenses/NOTICE`). Put `open_jtalk_dic_utf_8-1.11` as `ja-dic/` in the data
directory: `sys.dic`, `unk.dic`, `matrix.bin`, `char.bin` and the dictionary's `COPYING` (its licence, which must ship with it). Without it, or with a missing or damaged file,
`g2p ja` exits with status 2 and Python raises `RuntimeError`, both naming the file.

`G2p::new(data_dir)` and `Phonemizer(data_dir=...)` load every file below when it is present.

## Optional files

They are not in the wheel, because their licence is share-alike.

| File | What it adds | Made from | Licence |
|---|---|---|---|
| `de.lex` | German words | ipa-dict, Wiktionary | CC BY-SA |
| `it.lex`, `nl.lex`, `sv.lex`, `pt.lex` | word lists; the [table of the languages](built-in-languages.md#accuracy-and-speed) has the gain | Wiktionary, partly through WikiPron | CC BY-SA |
| `uk.lex` | the stress of Ukrainian words | Wiktionary, partly through WikiPron | CC BY-SA 4.0 / GFDL |
| `pt-ctx.g2p`, `it-ctx.g2p`, `fi-ctx.g2p` | words that the sentence decides ([heteronyms](heteronyms.md)) | text labelled by models that were trained on CC BY-SA treebanks | CC BY-SA |
| `zh-poly.g2p` | readings of Chinese characters for `readings` ([polyphones](polyphones.md)) | sentences of Chinese Wikipedia | CC BY-SA |
| `ar-dialect.g2p`, `ar-lex.tsv` | vowels and consonants of the Arabic dialects ([Arabic](arabic.md)) | see `licenses/NOTICE` | CC BY-SA 4.0 |
| `am-gem.tsv`, `am-verbs.tsv` | long consonants of Amharic | gemination lists and verb tables of the GFF Data Archive, Wiktionary | CC BY-SA 4.0 |
| `en-large.g2p` | a larger model for unknown English words, used with `POLYG2P_EN_MODEL=large`; left out for its size | CMUdict | BSD-style |

## Files in the wheel

The credits that the licences ask for are in `licenses/NOTICE`. The programs that built these files are not in the repository.

| File | Licence | Without it |
|---|---|---|
| `en.lex` | BSD-style, public domain, Apache-2.0 | English needs it |
| `en.g2p` | BSD-style, public domain | unknown words are spelled out |
| `en_homograph.g2p` | CC BY, CC0, public domain | read, lead, wind … keep their dictionary reading |
| `ru_*.lex` | MIT | stress falls back to a guess by the ending |
| `de-vietor.lex`, `de.l2s` | CC0 | German uses rules |
| `nb.lex`, `nb.l2s` | CC0 | Norwegian uses rules |
| `sv-nst.lex`, `sv.g2p`, `sv-read.lex` | CC0 | Swedish uses rules |
| `da.lex`, `da.g2p`, `da-read.lex` | CC0 | Danish uses rules |
| `lb.lex`, `lb.l2s` | CC0 | Luxembourgish uses rules |
| `af.lex`, `af.l2s` | CC BY 3.0, CC BY 2.5 ZA | Afrikaans uses rules |
| `nl-int.lex` | CC BY | Dutch uses rules |
| `zh.lex` | Unicode, MIT, Apache-2.0 | Mandarin, Gan, Xiang and Jin need it, Hakka and Eastern Min for text in Chinese characters |
| `yue.lex` | CC BY 4.0, BSD-2, Unicode, Apache-2.0 | Cantonese needs it |
| `fa.g2p`, `fa-read.tsv`, `prs-read.tsv` | CC0, CC BY 2.0 FR | Persian and Dari vowels are not restored |
| `ur.g2p`, `ur-read.tsv` | CC0 | Urdu vowels are not restored |
| `ps.g2p`, `ps-read.tsv` | CC BY 4.0, CC0 | Pashto vowels are not restored |
| `ar-msa.g2p` | Apache-2.0 | Arabic vowels are not restored |
| `am-suffix.tsv` | Apache-2.0 | long consonants of some Amharic suffixes are not read |

The tables in `data/` of the repository are compiled in; they need no file at run time.

## Facts taken from other sources

Some small tables compiled into the crate hold counts per ending or stem (never words with their transcriptions) derived from Wiktionary (CC BY-SA), partly through
WikiPron: `it_suffix.tsv`, `it_open.tsv`, `it_open_left.tsv` (Italian), `pt_open.tsv`, `pt_open_left.tsv`, `pt_pt_open_left.tsv` (Portuguese),
`ca_open.tsv` (Catalan), `nl_eren.tsv` (Dutch), `uk_suffix.tsv` and `uk_stem.tsv` (Ukrainian). Aggregate statistics are generally not
copyrightable. Empty them if you want no Wiktionary-derived material at all, and these languages fall back to their hand-written rules.

The Ukrainian ones are counts over the accented words of Wiktionary, no list of its words. `uk_stem.tsv` has 1,591 word starts of up to 8 letters, `uk_suffix.tsv` 8,000 endings of up to 9 letters; at least 3 dictionary
entries are behind every key, all forms of one entry count once, and no key is a whole word of Wiktionary. `tests/uk_limits.rs` holds the files to these limits.

Single readings that rest on one share-alike or copyleft source stand apart, so that they can be taken out in one step. They are written by
hand in polyg2p's own notation; no text or file of the source is included:

| Where | What | Rests on |
|---|---|---|
| `src/de/wiktionary_only.rs` | 157 German words | Wiktionary only |
| blocks marked "Wiktionary only" in `src/nl.rs`, `src/sv.rs`, `src/fr.rs`, `src/it.rs`, `src/pt.rs`, `src/pt_pt.rs`, `src/ro.rs`, `src/ca.rs`, `src/hu.rs`, `src/fi.rs`, `src/es.rs`, `data/fr_words.tsv` and `data/ar_colloquial.tsv` | words and rules | Wiktionary only |
| the "HornMorpho only" blocks in `src/ti.rs` | long consonants of Tigrinya words | the output of HornMorpho, a GPL program that is not included |
| the block marked "no source" in `src/it.rs` | 135 entries, most of them foreign names and loans | no source: our own reading |
| the sounds of `pt-pt` and `portuguese()` in `src/english_in.rs` | how Portugal says English words | Wiktionary only |

The frequent words listed in `data/rules/ms-arab.rules` were chosen by looking at Wiktionary's pairs of Malay spellings. How a single word is spelled is a
fact and generally not copyrightable.

The British English word list compiled into the crate, `data/en_gb_lex.tsv`, comes from Britfone (MIT; full notice in `licenses/NOTICE`). Britfone's author states
that its transcriptions started from CMUdict and that published dictionaries were consulted rather than included; polyg2p relies on that statement. Empty the file down to its header line if you
want none of it, and `en-gb` falls back to its rules.

## Counts from other dictionaries

The Italian stress table also counts the printed accents of Petrocchi's dictionary (1887-1891, public domain). For Ukrainian one dictionary has a table of its own, whole words, printed there or
inflected from its headwords:

| file | dictionary | forms | status |
|---|---|---|---|
| `uk_hrinchenko_forms.tsv` | Hrinchenko, 1907-1909 | 839,214 | public domain |

It is asked before the counts over Wiktionary.

## Scores that can be too high

The tables are counted from all words of their source. A score of the shipped program on Wiktionary words is therefore not a held-out one for Italian, Portuguese, Catalan, Dutch and Ukrainian, and can be too high.
How much it matters, on words that were kept apart by families, with the table counted once with and once without them (share of words right in the point that the table decides, all words alike | by frequency):

| table | words | had seen them | had not |
|---|---|---|---|
| Italian open or closed e, o | 23,823 | 93.1 \| 98.0 | **92.8 \| 97.3** |
| Italian stress by ending | 14,041 | 91.6 \| 88.8 | **90.9 \| 89.3** |
| Portuguese, Brazil, open or closed | 7,358 | 92.2 \| 96.5 | **91.5 \| 95.4** |
| Portuguese, Portugal, open or closed | 6,505 | 90.4 \| 92.8 | **89.5 \| 84.6** |
| Catalan open or closed | 7,338 | 88.6 \| 84.6 | **88.0 \| 87.5** |
| Dutch -eren | 1,585 | 83.9 \| 87.7 | **85.2 \| 92.4** |
| Ukrainian stress | 278,365 | 88.1 \| 77.5 | **70.0 \| 70.7** |

These are words that the program does not list by hand, and the figures by frequency rest on few common words. For Ukrainian they are without the dictionary above.
