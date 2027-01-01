# Data files

The wheel has everything it needs except Japanese, which reads through the Open JTalk dictionary (NAIST-jdic with Open JTalk's additions,
modified BSD; the notice is in `NOTICE`). Put `open_jtalk_dic_utf_8-1.11` as `ja-dic/` in the data
directory: `sys.dic`, `unk.dic`, `matrix.bin`, `char.bin` and the dictionary's `COPYING` (its licence, which must ship with it). Without it, or with a missing or damaged file,
`g2p ja` exits with status 2 and Python raises `RuntimeError`, both naming the file.

These optional files are not in the wheel, because their licence is share-alike. `G2p::new(data_dir)` and `Phonemizer(data_dir=...)` load them when present:

| File | What it adds |
|---|---|
| `de.lex`, `it.lex`, `nl.lex`, `sv.lex`, `pt.lex` | word lists; the [table of the languages](built-in-languages.md#accuracy-and-speed) has the gain |
| `uk.lex` | the stress of Ukrainian words |
| `pt-ctx.g2p`, `it-ctx.g2p`, `fi-ctx.g2p` | words that the sentence decides ([heteronyms](heteronyms.md)) |
| `ar-dialect.g2p`, `ar-lex.tsv` | vowels and consonants of the Arabic dialects ([Arabic](arabic.md)) |
| `am-gem.tsv`, `am-verbs.tsv` | long consonants of Amharic |

## Every file

`G2p::new(data_dir)` and `Phonemizer(data_dir=...)` load these when present.

| File | Source | License | In the wheel | Without it |
|---|---|---|---|---|
| `en.lex` | CMUdict; words it lacks from Moby Pronunciator; hand-written corrections and newer words (`tools/en_fix.tsv`, `tools/en_new.tsv`) | BSD-style, public domain, Apache-2.0 | yes | English needs it |
| medicine names ([docs](en-medicine.md)) | pronunciations printed on US drug labels (openFDA), `tools/en_medicine.py`; endings of generic names written by hand | public domain, CC0 | yes (compiled in) | read like any unknown word |
| `en.g2p` | trained on `en.lex` | BSD-style, public domain | yes | unknown words are spelled out |
| `en-large.g2p` | trained on CMUdict | BSD-style | no | `POLYG2P_EN_MODEL=large` uses it |
| `ru_*.lex` | RUAccent dictionaries | MIT | yes | stress falls back to suffix rules |
| `da.lex` | NST pronunciation lexicon for Danish (Språkbanken, National Library of Norway), `tools/da_build_lex.py` | CC0 | yes | letter rules (no compound splitting) |
| `ru-ctx.g2p` | distilled from RUAccent | MIT | compiled in | |
| `ru-glance.g2p` (in `data/`) | distilled from `ru-ctx.g2p` on sentences of Tatoeba and Wikinews ([docs](russian.md#the-first-look)) | MIT; CC BY 2.0 FR, CC BY 4.0; attribution in NOTICE | compiled in | |
| `es_loans.tsv` (in `data/`) | foreign words in Spanish, written for this project ([rules and sources](results/es.md#foreign-words)) | Apache-2.0 | compiled in | |
| `hak_han.tsv` (in `data/`) | Hakka in Chinese characters: word lists of the Hakka Affairs Council (Taiwan), Hànyǔ fāngyīn zìhuì (1962, lexibank/beidazihui), 廣韻 (tshet-uinh-data); `tools/build_romanised.py` | Open Government Data License 1.0 (Taiwan), CC BY 4.0, CC0; attribution in NOTICE | compiled in | |
| `cdo_han.tsv` (in `data/`) | Eastern Min in Chinese characters: index of the *Dictionary of the Foochow Dialect* (1929, only3km/ciklinbekin), Hànyǔ fāngyīn zìhuì and cíhuì (1962, 1964, lexibank), 廣韻 (tshet-uinh-data); `tools/build_romanised.py` | the index: public domain in the United States, its transcription MIT; CC BY 4.0, CC0; attribution in NOTICE | compiled in | |
| `ja_accents.tsv` (in `data/`) | UniDic 2.1.2 as packaged in unidic-lite; `tools/ja_accents.py` | BSD (one of its three licences); text in NOTICE | compiled in | |
| `en_homograph.g2p` | trained on CC BY, CC0 and public-domain sentences ([sources](en_homograph_licence_notes.txt)) | CC BY attribution in NOTICE | yes | English heteronyms (read, lead, wind, ...) keep their dictionary reading; `POLYG2P_EN_HOMOGRAPH=off` ignores the file |
| `sv-nst.lex` | NST Pronunciation Lexicon for Swedish (Språkbanken, National Library of Norway), converted by `tools/sv_nst_lex.py`, with 43,000 names; acronyms and abbreviations left out | CC0 1.0 | yes | Swedish words outside the built-in tables go to the rules and the compound splitter |
| `nl-int.lex` | 27,000 Dutch words with the main stress and some vowels of the list of the Instituut voor de Nederlandse Taal in ipa-dict, `tools/nl_build_lex.py` | CC BY (version not stated by ipa-dict) | yes | Dutch uses rules |
| `english_in.tsv` (in `data/`) | English words in 21 languages (Portugal apart from Brazil) with neutral English sounds: readings of `en.lex` ([tools](../tools/english_in)), chosen by word frequency | as `en.lex` | compiled in | |
| `de_english.tsv` (in `data/`) | English words in German sounds, from the English reading of polyg2p (`en.lex`), `tools/de_english.py`; about 200 by hand | as `en.lex`, Apache-2.0 | compiled in | |
| `id_e.tsv` (in `data/`) | which e of 4,000 rarer Indonesian words is a schwa: g2p-id, checked with ipa-dict, `tools/id_e.py` | MIT | compiled in | |
| `ja_readings.tsv` (in `data/`) | readings of 404 Japanese words from UniDic 2.1.2, `tools/ja_readings.py` | BSD (one of its three licences) | compiled in | |
| `am_stems.txt` (in `data/`) | Amharic stems behind prepositions, from word counts of the Amharic News Text dataset | CC BY 4.0 | compiled in | |
| `am_heard.tsv`, `am_length.bin` (in `data/`) | long consonants of Amharic words, measured in the recordings of Dataset.ET Amharic Speech v0.2.0 (CC BY 4.0, attribution in NOTICE) | Apache-2.0 with attribution | compiled in | `tools/am_length` |
| `am_context.tsv` (in `data/`) | Amharic words with two readings, a list written for this project | Apache-2.0 | compiled in | |
| `en_words.tsv` (in `data/`) | names and new words of English, written for this project | Apache-2.0 | compiled in | |
| `de-vietor.lex`, `de.l2s` | Viëtor, *Deutsches Aussprachewörterbuch* (1921), and letter-to-sound trees trained on it | CC0 | yes | German uses rules |
| `nb.lex`, `nb.l2s` | NB Uttale, Språkbanken | CC0 | yes | Norwegian uses rules |
| `lb.lex`, `lb.l2s` | Lëtzebuerger Online Dictionnaire | CC0 | yes | Luxembourgish uses rules |
| `af.lex`, `af.l2s` | NCHLT-inlang and Lwazi dictionaries | CC BY 3.0, CC BY 2.5 ZA | yes | Afrikaans uses rules |
| `da.g2p`, `sv.g2p` | models for the words the NST lexicons do not have, trained on them (`tools/train_lex_g2p.py`; [Danish](results/da.md#a-model-for-the-words-the-lexicon-does-not-have-2027-01-01), [Swedish](results/sv.md#a-model-for-the-words-the-lexicon-does-not-have-2027-01-01)) | CC0 | yes | endings, compounds of listed words and letter rules |
| `da-read.lex`, `sv-read.lex` | what these two models read for 200,000 frequent words, taken from the word counts of NST N-gram (Danish news text, Swedish) | CC0 | yes | the same readings, slower |
| `zh.lex` | Unihan, jieba, McBopomofo, AISHELL, THCHS-30, OpenCC | Unicode, MIT, Apache-2.0 | yes | Mandarin, Gan, Xiang and Jin need it, Hakka and Eastern Min for text in Chinese characters |
| `yue.lex` | rime-cantonese, HKCanCor, ToJyutping, Unihan, OpenCC | CC BY 4.0, BSD-2, Unicode, Apache-2.0 | yes | Cantonese needs it |
| `fa.g2p` | trained on HomoRich-G2P-Persian and Tatoeba text | CC0, CC BY 2.0 FR | yes | Persian vowels are not restored |
| `fa-read.tsv` | HomoRich-G2P-Persian (`tools/fa_read_words.py`) | CC0 | yes | some Persian words that stand alone are misread |
| `prs-read.tsv` | HomoRich-G2P-Persian, Tajik words of HPLT 2.0 (`tools/tg_words.py`; its CC0 covers the packaging), `ur-read.tsv` (`tools/prs_words.py`); Dari also needs `fa.g2p` | CC0 | yes | Dari has the vowels of Tehran |
| `ur.g2p`, `ur-read.tsv` | trained on Wikidata, IndicCorpV2, Common Voice and HomoRich text; own readings | CC0 | yes | Urdu vowels are not restored |
| `ps.g2p`, `ps-read.tsv` | trained on, and with readings from, the Open Pashto-English Dictionary (Milanova, Bradley, Kreidl) | CC BY 4.0, CC0 | yes | Pashto vowels are not restored |
| `de.lex` | ipa-dict, Wiktionary | CC BY-SA | no | German uses rules |
| `it.lex`, `nl.lex`, `sv.lex`, `pt.lex` | WikiPron, Wiktionary (`it.lex` also from the stress-marked IPA in the kaikki.org extract, `tools/it_kaikki.py`) | CC BY-SA | no | rules only |
| `uk.lex` | Wiktionary stress marks (kaikki.org extract, `tools/uk_kaikki.py`) + WikiPron | CC BY-SA 4.0 / GFDL | no | stress from endings and word starts |
| `pt-ctx.g2p`, `it-ctx.g2p` | Tatoeba sentences labelled by Stanza models trained on CC BY-SA / CC BY treebanks ([heteronyms](heteronyms.md)) | CC BY-SA chain | no | the word list in `data/hetero_<lang>.tsv` keeps the rules' reading |
| `fi-ctx.g2p` (in `data/`) | free running text labelled by a Stanza Finnish model trained on CC BY-SA treebanks ([heteronyms](heteronyms.md#finnish-boundary-gemination)) | CC BY-SA chain | no | the forms it decides (antaa, käy, tee, halua, ...) keep the dictionary default: no gemination |
| `am-gem.tsv` | hand-marked Amharic gemination lists and Armbruster verb tables (GFF Data Archive), Wiktionary romanisations, CC BY-SA 4.0; heteronym rows from a CC BY 4.0 lexicon | CC BY-SA 4.0 | no | the long consonants of the listed words, before the built-in verb table (`src/am_verbs.tsv`); without the file the built-in table and the suffix rules remain |
| `am-verbs.tsv` | verb rules (root list and templates) learnt from the Armbruster verb tables (GFF Data Archive), CC BY-SA 4.0 | CC BY-SA 4.0 | no | unwritten long consonants in the forms of listed verb roots, for words `am-gem.tsv` does not list; without the file the built-in verb table |
| `am-suffix.tsv` (`packs/`) | hand-written suffix rules (plural -očč and its clitics, possessive -aččäw / -aččɨn, conjunction -nna, -ñña, -nnät), no third-party data in the file | Apache-2.0 | yes | unwritten long consonants carried by a suffix, for words `am-gem.tsv` does not list; none without the file |
| `ar-dialect.g2p` | tagger for the vowel marks and the word-dependent consonants of every Arabic code ([docs/arabic.md](arabic.md); attributions in NOTICE) | CC BY-SA 4.0 | no | every Arabic code reads through `ar-msa.g2p` |
| `ar-lex.tsv` | per-word consonant reflexes for the Arabic dialects (attributions in NOTICE) | CC BY-SA 4.0 | no | the rules' defaults and word lists |
| `ar-lev.g2p` | older Levantine tagger | GPLv2 / CC BY-SA chain | no (superseded by `ar-dialect.g2p`, not in the pack) | the Levantine codes read through `ar-msa.g2p` |
| `ar-msa.g2p` | own training on UN, CC BY, CC0 and public-domain text, vowel marks from CATT (Apache-2.0) | Apache-2.0 | yes | Arabic vowels are not restored |

## Building them

Rebuild from the public sources in `sources/`:

```console
uv run tools/build_data.py --out data-out            # English
uv run tools/build_data.py --out data-out --ccbysa   # + Italian, German
uv run tools/sv_nst_lex.py swe030224NST.pron build-data/sv_nst.tsv && target/release/build_lex build-data/sv_nst.tsv data-out/sv-nst.lex
uv run tools/ru_build_lex.py /path/to/Russian-G2P/ru_lexicon data-out
uv run tools/da_build_lex.py /path/to/dan030224NST.pron data-out   # Danish (NST lexicon, CC0; writes data-out/da.lex and da_train.tsv)
uv run --no-project --with torch --with numpy python tools/train_lex_g2p.py --help   # da.g2p, sv.g2p: the large model first, then the small one it teaches
uv run --no-project python tools/read_words.py ngram1-1.frk build-data/sv_nst.tsv 200000 | target/release/read_table data-out/sv.g2p data-out/sv-nst.lex data-out/sv-read.lex   # compares every row with the model (also alone: read_table --check); again after every change of the model or the lexicon; da alike
target/release/build_lex --fix tools/lex_fix.tsv nb data-out/nb.lex fixed/nb.lex   # corrected entries; also en, lb, da, de-vietor, sv-nst
uv run tools/train_g2p.py build-data/en_train.tsv models/en_small --epochs 24 --d 96 --ff 256 --layers 2
uv run tools/bundle_wheel_data.py                    # refresh the data shipped in the package
```

The build is deterministic and reproduces the lexicons byte for byte. Scripts
that need packages declare them inline, so `uv run` installs them.

## Facts taken from other sources

Some small tables compiled into the crate hold counts per ending or stem
(never words with their transcriptions) derived from Wiktionary, partly through
WikiPron: `it_suffix.tsv`, `it_open.tsv`, `it_open_left.tsv` (Italian),
`pt_open.tsv`, `pt_open_left.tsv`, `pt_pt_open_left.tsv` (Portuguese),
`ca_open.tsv` (Catalan), `nl_eren.tsv` (Dutch), `uk_suffix.tsv` and
`uk_stem.tsv` (Ukrainian). Aggregate statistics are generally not
copyrightable. Empty them if you want no Wiktionary-derived material at all,
and these languages fall back to their hand-written rules.

### What the Ukrainian counts still hold

`uk_stem.tsv` and `uk_suffix.tsv` are counts over the accented words of
Wiktionary (`tools/uk_stress.py`). In version 0.3.0 8,260 of the word starts and
1,641 of the endings were whole words of it. Those 9,901 keys are gone; two
dictionaries stand in their place ([uk](results/uk.md)). What remains:

| | rows | longest key | fewest words behind a key | rest on one dictionary entry | on two | on three or more |
|---|---|---|---|---|---|---|
| word starts, `uk_stem.tsv` | 18,123 | 8 letters | 2 | 11,243 | 4,634 | 2,246 |
| endings, `uk_suffix.tsv` | 12,670 | 9 letters | 3 | 4 | 116 | 12,550 |

So no row is a word of Wiktionary, but most of the word starts are the start of
the forms of one single word or of two. That is closer to a list of stems than a
count should be. `tools/uk_stress_limited.py` counts with at least three entries behind
each key and far fewer rows; with it everyday sentences are about as good as
with the counts of version 0.3.0 ([uk](results/uk.md)). `tools/count_tables.py --check` counts
the shipped files again, and `tests/uk_limits.rs` holds them to the lengths and
numbers of rows above. Both may be emptied: the two dictionaries and the rules remain.

Single readings that rest on one share-alike or copyleft source stand apart, so that they can be taken out in one step. They are written by
hand in polyg2p's own notation; no text or file of the source is included:

| Where | What | Checked against |
|---|---|---|
| `src/de/wiktionary_only.rs` | 157 German words | Wiktionary only |
| marked blocks in `src/nl.rs` (17 words) and `src/sv.rs` (6) | Dutch and Swedish words | Wiktionary only |
| the rows under "WIKIPRON DEV" in `data/ar_colloquial.tsv` | 102 words of Arabic dialects | corrected after development words of WikiPron |
| the "HornMorpho only" blocks in `src/ti.rs` | long consonants of Tigrinya words | the output of HornMorpho (GPL program, not included); [ti](results/ti.md) has the scores without them |
| blocks marked dev-only in `src/fr.rs`, `src/it.rs`, `src/pt.rs`, `src/pt_pt.rs`, `src/ro.rs`, `src/ca.rs`, `src/hu.rs`, `src/fi.rs`, `src/es.rs` and `data/fr_words.tsv` | words and rules without a second source (Italian: 235 entries, Catalan: 164) | development words of WikiPron |
| the block marked "no source" in `src/it.rs` | 135 entries, most of them foreign names and loans, and 12 French words in -ette in `as_etta` | no source: our own reading; once compared with IFD, STRESYL or DiPI |
| the sounds of `pt-pt` and `portuguese()` in `src/english_in.rs` | how Portugal says English words | development words of WikiPron, no second source |

The Italian lexicon of Festival (IFD, Debian package `festlex-ifd`, (C) IFM Development Team, ISTC-CNR and ITC-irst) is under the GNU GPL, version 2 or later. It is used only as a check:
words of ours were compared with it. No file, list or count of it is copied, and it is not in the repository or the wheel. STRESYL (ISTC-CNR) and the DiPI (Canepari) state no licence that we found and are not used any more.
The 940 entries of the lists of `src/it.rs` that were once compared with these three now have a source or a label of their own: [it-petrocchi.tsv](results/it-petrocchi.tsv).

### These tables had seen the test words

Until 2027-01-01 the tables for Italian, Portuguese, Catalan, Dutch and
Ukrainian were counted on all words of the source, including the test words
(sha256(word) % 5 = 0). **All scores published before that date for Italian,
Portuguese (Brazil and Portugal), Catalan, Dutch and Ukrainian, test scores
included, were made with a table that had seen the test words, and can be too
high.** They are not held-out scores, whatever the table they stand in calls
them. The three `*_open_left.tsv` tables are newer and were never published in
that state.

### What ships and what is scored

The tables in `data/` are counted from all words, test words included: a
reader of polyg2p gains nothing when a fifth of the common words is kept out of
them. A score on test words therefore never comes from the program as it
ships, but from one built with tables that have not seen them:

    uv run tools/count_tables.py --check --left INPUTS          # the shipped tables are the counts of all words
    uv run tools/count_tables.py --held-out DIR --left INPUTS   # the same without the test words, into DIR
    uv run tools/held_out_build.py INPUTS                       # builds the program with those, prints its path

INPUTS are `--petrocchi DIR --kaikki-uk FILE --hrinchenko-uk FILE --holoskevych-uk FILE`. The
held-out build also drops the test words from `it_petrocchi.tsv`,
`uk_hrinchenko.tsv`, `uk_hrinchenko_forms.tsv` and `uk_holoskevych_forms.tsv`. `g2p --counted-from` says which kind a program is
(`data/counted_from.txt`); `tools/eval_rules.py --split test` refuses the
shipped one in these languages, and `tools/eval_acc.py` writes that its number
is not held out.

How much it matters, on words that are not test words, families of words kept
apart, the table counted once with and once without the words it is scored on
(share of words right in the point the table decides; all words alike | by
frequency):

| table | words | had seen them | had not |
|---|---|---|---|
| Italian open or closed e, o | 23,823 | 93.1 \| 98.0 | **92.8 \| 97.3** |
| Italian stress by ending | 14,041 | 91.6 \| 88.8 | **90.9 \| 89.3** |
| Portuguese, Brazil, open or closed | 7,358 | 92.2 \| 96.5 | **91.5 \| 95.4** |
| Portuguese, Portugal, open or closed | 6,505 | 90.4 \| 92.8 | **89.5 \| 84.6** |
| Catalan open or closed | 7,338 | 88.6 \| 84.6 | **88.0 \| 87.5** |
| Dutch -eren | 1,585 | 83.9 \| 87.7 | **85.2 \| 92.4** |
| Ukrainian stress | 278,365 | 88.1 \| 77.5 | **70.0 \| 70.7** |

Ukrainian loses most: its table counted the other forms of the same word.
These held-out figures are of the first recount. The words here are those the program does not list by hand; the figures by
frequency rest on few common words.

### Counts from other dictionaries

Since 2027-01-01 the Italian stress table also counts
the printed accents of Petrocchi's dictionary (1887-1891, public domain;
`tools/it_petrocchi.py`, `tools/it_stress_table.py`). For Ukrainian
two dictionaries have tables of their own, whole words, printed there or
inflected from their headwords with the rules of Smal-Stockyj's grammar (1913,
public domain):

| file | dictionary | forms | status |
|---|---|---|---|
| `uk_holoskevych_forms.tsv` (`tools/uk_holoskevych.py`) | Holoskevych, Правописний словник, Kharkiv 1929 | 577,695 | by our reading public domain in the United States and the European Union; **in Ukraine probably protected until the end of 2059** (rehabilitation in 1989, Law No. 2811-IX, Art. 31(6)) |
| `uk_hrinchenko_forms.tsv` (`tools/uk_hrinchenko.py`) | Hrinchenko, 1907-1909 | 839,214 | public domain |

They are asked where no word start of the counts over Wiktionary is known,
before their endings; where the two differ, the newer one counts. To take
Holoskevych out, empty `data/uk_holoskevych_forms.tsv` and build again: nothing else
needs it, and [uk](results/uk.md) has the scores without it. Right stress among the 30,000 most frequent words,
test words left out:

| table | reference | words in the counts, before -> now | held out, families apart, before -> now |
|---|---|---|---|
| Italian stress | IFD lexicon (check only) | 97.5 -> 98.1 | **97.2 -> 97.8** |
| Ukrainian stress | Wiktionary, 19,524 words | 91.1 -> 94.4 | **74.9 -> 81.3** (Hrinchenko whole, with his first 671,080 forms, no Holoskevych; main at `107aac96`) |

`it_petrocchi.tsv` lists the words whose printed accent the rules and the
tables miss. Petrocchi's open and closed vowels and, for Portuguese,
Figueiredo's were tried as counts too and made held-out words worse, so these
tables still come from WikiPron alone.

The stress is not seen by `tools/eval_acc.py`, which removes the marks.
`tools/reading_changes.py` compares two builds with the stress, on the most
frequent words; run it after every change of a table:

    uv run tools/reading_changes.py uk OLD_G2P NEW_G2P --ref REFERENCE.tsv --max-worse 0

The frequent words listed in `data/rules/ms-arab.rules` were chosen by looking
at Wiktionary's pairs of Malay spellings. How a single word is spelled is a
fact and generally not copyrightable.

The British English word list compiled into the crate, `data/en_gb_lex.tsv`,
comes from Britfone (MIT; full notice in `NOTICE`). Britfone's author states
that its transcriptions started from CMUdict and that published dictionaries
were consulted rather than included; polyg2p relies on that statement. An
entry is kept when Wiktionary's UK pronunciations, if they have the word, give
the same form; words they lack are kept on a stress check alone (a check, no
Wiktionary text is copied). Empty the file down to its header line if you
want none of it, and `en-gb` falls back to its rules
([docs/english-accents.md](english-accents.md)).
