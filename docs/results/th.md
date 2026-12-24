# Thai (`th`)

`src/th.rs`, Central Thai (Bangkok). Thai has no spaces between words and leaves vowels unwritten, so a run of letters is
cut into words (cheapest path over `data/th_words.txt`), each word is read from `data/th_lex.tsv` or by a syllable grammar
(clusters, unwritten vowels, linking syllables, letters silenced by `์`, leading ห and อ), and the tone follows from consonant
class, tone mark and syllable type.

Notation: Chao letters after the syllable, mid `˧`, low `˨˩`, falling `˥˩`, high `˦˥`, rising `˩˩˦`; long vowels `ː`; `tɕ tɕʰ`;
`ia ɯa ua`; a short open syllable ends in `ʔ` at the end of a word group.

Text: Thai digits, numbers (CLDR rules), decimals, clock times (`10.30 น.`), telephone numbers, ranges, `ๆ`, `ฯ`, units and month
names after CLDR, common abbreviations (`พ.ศ.`, `ดร.`; unknown ones of only consonants are spelled: `ส.ส.`), `฿`. Latin words go to
the English engine.

## Data and licences

| file | size | what | licence |
|---|---|---|---|
| `data/th_words.txt` | 704 KB, 30 790 words | words and costs for the segmenter, from PyThaiNLP `words_th.txt` and `tnc_freq.txt` | CC0 1.0 |
| `data/th_lex.tsv` | 58 KB, 1 247 entries | irregular words and word parts, respelled in regular Thai spelling | own work |

The respellings were written by the authors, choosing words by corpus frequency and by the errors on the dev split; the
Wiktionary dev words and the respelling column of Thai_W2P were used to find and check them. Thai_W2P states no source, so
nothing is taken from it as data.

## Accuracy

WikiPron `tha_thai_broad`, exact word with tones, split by `sha256(word) % 5` (`tools/eval_rules.py`). Errors were read on
dev only.

| split | words | polyg2p word acc | PER | espeak-ng 1.52 `th` word acc | PER |
|---|---|---|---|---|---|
| dev | 13 821 | 88.5% | 3.1% | 0.0% | 99.9% |
| **test** (one run, 2026-12-22, commit 2b8b006) | 3 400 | **88.5%** | 3.2% | 0.0% | 99.0% |

The test line is from before 2026-12-23. Since then the last syllable of an English loan that has lost a voiceless stop or fricative in Thai has the high
tone (`ไซต์ เมาส์ ฟอนต์ ลิงก์`, not `ปอนด์ เลนส์`): S. Saelee, Liberal Arts Journal 13(1), 2013, pp. 21-22 (so03.tci-thaijo.org/index.php/liberalarts/article/view/17142). espeak's `th` voice does not read the
script (`คน` khˈa2n, `รัก` rmk): without tones, length, stress and glottal stops it has 0.8% of the dev words, polyg2p 94.2%.

4.9% of the dev words and 4.2% of the test words are whole entries of the lexicon; dev words that are not score 88.3%, the
same as all. The lexicon was written while reading the 22 000 most frequent words against Thai_W2P, without looking up whether a
word is in the test split, so a few test words were seen there in another source's reading.

Segmentation (sentences split by the same hash, test scored once):

| set | split | gold words | boundary F1 | word F1 | our words that cross a gold word |
|---|---|---|---|---|---|
| Wisesight 1000 (CC0) | dev | 13 003 | 92.8% | 85.0% | 0.27% |
| | test | 3 254 | 92.9% | 85.6% | 0.15% |
| UD Thai-PUD (CC BY-SA, evaluation only) | dev | 17 211 | 90.4% | 77.7% | 0.30% |
| | test | 4 307 | 90.4% | 77.6% | 0.25% |

The references split compounds that the word list keeps whole, which does not change the reading; words that cross a gold word do.

Both words around a hyphen are read (`ไทย-ลาว`), and unit symbols in Latin letters after a number (`5 km`) are the unit names of CLDR.

## Known gaps

* English loans: the high tone in stopped syllables, short vowels and the falling last syllable are right only for listed words.
* Words spelled alike with two readings (`เพลา`, `ตากลม`) get one reading.
* The full forms of titles, ranks, laws and addresses in the abbreviation table were written by the authors. The
  abbreviations are in PyThaiNLP's list, the full forms were not checked against a published list.
* `ๆ` repeats one word of the segmenter, also where a phrase is meant.
* Numbers with spaces between their groups are one number each, in a list and on both sides of a range (`2 000-3 000 บาท`).
