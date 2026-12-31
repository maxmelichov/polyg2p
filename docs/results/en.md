# English results

The current numbers are in the 2026-12-22 section; the first table is from 2026-10-23.

Measured with `tools/eval_acc.py en --data data-out` (20k most frequent words,
frequency-weighted, against WikiPron/Wiktionary US broad transcriptions, both
systems collapsed to a shared broad phone set) and `tools/homographs.py`.

| | polyg2p | espeak-ng 1.52 |
|---|---|---|
| word accuracy, strict | **97.7%** | 96.7% |
| phoneme error rate | **2.1%** | 2.8% |
| word accuracy, unstressed ɪ = ə | **98.6%** | 97.6% |
| homographs in context, Wikipedia Homograph Data eval split (1,615 sentences) | 71.3% with the keyword rules of that time (removed since); 91.7% with the optional model of that time | 72.9% |

## 2026-12-22

Before = the build at 582d6ec, after = the wheel data and code of this date, both against espeak-ng through the same scorer.
"dev" items were read while the rules and the model were made; "test" is a fifth of every new set (sha256 of the item), scored once at the end.
The WikiPron rows are development scores: that list has been used for tuning since the start.

| set | items | before | after | espeak-ng |
|---|---|---|---|---|
| WikiPron US, 20,000 most frequent words, weighted (development) | 20,000 | 97.94% (PER 2.01%) | 97.95% (PER 1.96%) | 96.7% (2.8%) |
| WikiPron US, every word (development) | 80,992 | 63.6% (PER 10.0%) | 68.4% (PER 8.1%) | 61.8% (9.7%) |
| WikiPron US words outside the lexicon (development) | 6,000 | 46.1% (PER 15.2%) | 47.6% (PER 14.1%) | 45.5% (13.8%) |
| PhonBench English words, dev / test | 192 / 55 | 67.2 / 78.2% | 71.4 / 81.8% | 65.1 / 63.6% |
| PolyNorm en-US, sentence read like its spoken form, dev / test | 434 / 106 | 43.5 / 43.4% | 92.2 / 85.8% | 35.5 / 40.6% |
| NeMo text normalization tests, same measure, dev / test | 382 / 97 | 55.0 / 50.5% | 80.9 / 81.4% | 33.5 / 30.9% |
| heteronyms: Wikipedia Homograph Data, dev / test | 12,929 / 3,173 | 57.5 / 57.9% | 94.8 / 95.2% | 71.6 / 72.8% |
| heteronyms: LlamaHD, dev / test | 2,604 / 656 | 49.7 / 45.6% | 92.4 / 92.5% | 64.4 / 67.7% |
| heteronyms: heteronym-bench, dev / test | 238 / 61 | 48.7 / 44.3% | 92.4 / 86.9% | 53.4 / 49.2% |
| heteronyms: UD English-EWT, 162 earlier words, dev / test | 908 / 218 | 51.5 / 52.3% | 97.1 / 95.4% | 84.5 / 81.7% |
| heteronyms: UD English-EWT, 151 added words, dev / test | 217 / 55 | 60.8 / 61.8% | 96.3 / 96.4% | 68.2 / 72.7% |
| noun / verb stress (prosodic-abx + osf.io/pkrh8), dev / test | 125 / 23 | 62 / 12 right | 122 / 23 right | 88 / 18 right |

The normalization sets are scored by phonemes: the written sentence has to come out like its spoken form, commas and spaces aside, each system
against its own reading of the spoken form. The PolyNorm test score is 6 points under its dev score, so part of the dev gain is fitted to the
dev sentences; expect the test number.

What changed:

- `src/en_text.rs`: one pass before the word split writes out dates, times, money, phone numbers, addresses, web addresses, codes, units of
  scale and acronyms by their shape.
- Heteronyms: `en_homograph.g2p` (2.1 MB, 313 words; 337 words and 2.2 MB since the section below) is in the wheel. It is trained on CC BY, CC0 and public-domain text only
  ([sources](../en_homograph_licence_notes.txt)). Without the file a heteronym keeps its dictionary reading (the "before" column).
- Lexicon: 58,000 words from the Moby Pronunciator (public domain) that CMUdict lacks, and `tools/en_new.tsv` for newer words.
- The unknown-word model is trained on the larger lexicon, at the same size.

Speed, 50,000 Tatoeba sentences, user CPU time, best of 7 runs, three rounds: 0.85-0.90 s before, 0.83-0.85 s after.

Known errors: "lead" written for "led", `read` with no tense cue ("Every night I read to my kids"), rare senses (`bass` the fish, a `minute`
crack, `bow` for a knot or an archer), verb readings after a plural noun ("Prices decrease when"), web addresses with run-together words,
serial numbers and licence plates.

### Same day: compounds, prefix and suffix joins, 24 more heteronyms

Development sets only; the test sets were not run again.

| set | items | before | after |
|---|---|---|---|
| WikiPron US, 20,000 most frequent words, weighted | 20,000 | 98.0% (PER 2.0%) | 98.0% (PER 1.9%) |
| WikiPron US, every word | 80,992 | 68.4% (PER 8.1%) | 69.0% (PER 7.9%) |
| WikiPron US words outside the lexicon | 30,882 | 48.1% (PER 14.4%) | 49.2% (PER 14.2%) |
| PhonBench English words | 192 | 71.4% | 72.4% |
| heteronyms: UD English-EWT, 175 added words | 234 | 91.9% | 96.6% |
| `tests/en_homograph_dev3.tsv`, all 201 sentences | 201 | - | 89.1% |

- Words of the lexicon are joined with the changes CMUdict has at the seam (`join_suffix`, `join_prefix` in `src/en.rs`), and a known word plus
  a second element of `data/en_compound_tails.tsv` is a compound (washstand, greatcoat). British -ise words follow the -ize word.
- Lexicon: about 1,070 more hand-written entries (`tools/en_fix.tsv`) go over CMUdict and Moby. Second elements keep their long vowel
  (touchscreen, masterpiece). Moby entries without a written r (underfed), with iŋ or with ɪkəli are repaired or left out.
- An add-on network (0.2 MB, `tools/homograph_addon.py`) decides 24 noun / verb pairs more. Labels: `tools/homograph_clean_pos.py`; on a fifth of
  its pool that was held out it agrees with the label in 703 of 726 sentences, the dictionary reading in 359.

What reads worse than Wiktionary now: productive re- before a stressed syllable has ᵻ (rebrand ɹᵻbɹˈænd), like rebuild in the lexicon and like
espeak-ng; Wiktionary has iː.

## Reading errors in books (2026-12-23)

- A single quotation mark before a word of one or two letters ('No.', 'I know', 'We were') opens a quotation; it was kept as an apostrophe and
  the word was spelled or misread. 'em, 'n' and the like stay clitics.
- Plurals of acronyms read as the acronym and s (MPs, ATMs, LEDs). Three letters with C, D or M (CII, CID) are an acronym unless a heading
  word stands before them (Chapter CII). US, IT and WHO beside another word in capitals are the words (AND HEEDING IT).
- A dropped g (takin', nothin') reads like the word with g, with n.
- Moby Pronunciator writes some stresses before the unwritten vowel of l or n (pertinacity, journalize): the stress goes to the next vowel.
- The vowel of near is ɪɹ everywhere (hear, serious); CMUdict has both IY R and IH R for it. Words in -ism end in ɪzəm.
- By hand: taupe, kine, snark, lamed, Jehu, authoress, perfect (also in `data/en_homograph.tsv`), epistemological, cerebrospinal, extralegally, iminourea. PAC, LAN and MAC
  are words; "an upset win" has the noun. o before ph and before one f and a vowel is ɑː (catastrophic, profit), not the ɔː of off.

| set | items | before | after |
|---|---|---|---|
| WikiPron US, the changed lexicon words it has (without the near vowel), development words, sounds without stress; ɑ and ɔ count as one | 184 | 113 right (PER 6.1%) | 122 right (PER 5.2%) |

## Medicine names (2026-12-23)

Names of medicines outside the lexicon: a table of 1,615 names with the pronunciation of the US label and a rule for 112 endings of generic names.
Of 73 generic names with such an ending that were set apart (but looked at since), 78.1% are fully right by the rule instead of 31.5%; brand names
outside the table do not change. Method, source and all scores: [medicine names](../en-medicine.md).

## Words outside the frequent ones (2026-12-23)

WikiPron US words, sounds without stress. All figures here are development figures. "Read" words were looked at one by one; the words of "not read" were
not, but their score was printed beside every candidate and decided which rules were kept. The remaining fifth of the list was meant to stay
unscored; it was scored several times during the work, so it is no test set any more and has no row.

| set | words | before | after |
|---|---|---|---|
| read | 43,017 | 69.15% | 70.5% |
| not read | 21,567 | 69.20% | 70.4% |
| 20,000 most frequent words, weighted | 20,000 | 97.98% | 98.03% |

The "after" column was measured on a copy of the rules with the shipped lexicon; it is to be repeated with the program. The first version of the
rules, measured with the program, had 70.53, 70.47 and 98.03%.

- Lexicon: where CMUdict's first reading of a rare word stands alone against Moby and the letter-to-sound model, and Moby's is one of the usual
  readings of the spelling, Moby's is taken (`tools/en_vote.py`, 1,658 words in `tools/en_vote.tsv`). Inflected and derived forms follow their stem; names and French,
  Spanish and Latin endings keep CMUdict; a word among the 30,000 most frequent is only changed when its row was read
  (`tools/en_vote_read.txt`). The vowel of -ile and -ate is ə, of -ages and -uit ɪ.
- Slips of CMUdict and the pinyin names it reads by English spelling are corrected by hand in `tools/en_fix.tsv`: 88 entries, 52 of them words of
  the scoring list (31 read, 12 not read, 9 of the remaining fifth), so that part of the gain (at most 0.07 points) is fitted word by word.
- `src/en_derive.rs`: words made from a word of the lexicon. Combining forms (neurolinguistics, micro-, bio-, geo-), be-, co-, de-, fore-;
  endings that replace an ending or move the stress (inundation, equipollence, abaci, employability, kitchenesque, Stocktonian); -s, -ly and
  -ness after such a word. A form before a base of one syllable takes the stress (cybercrime, megachurch), as in 384 of 421 such words of the lexicon.
- Chinese names and words in pinyin (Changzhou, guanxi) are read by syllables, the last one stressed.
- re- before the stress is ɹiː in a word the lexicon lacks (rebrand); -ic has s before -ism and -ist (Slavicist); markedly, crackedly have ᵻd;
  handleable keeps its ə.
- An unknown name and 's is read as the name and the ending (it was read as one word).

Gains and losses are read and unseen words together, measured on a copy of the rules before they were written in Rust.

| rule | words gained | words lost |
|---|---|---|
| combining forms and prefixes | 215 | 26 |
| endings | 220 | 32 |
| -onian | 31 | 8 |
| pinyin | 94 more than lost | |
| re- | 34 | 11 |
| the joins of -ism, -ist, -edly, -able | 13 | 4 |

Running text, from about 150 news-like sentences:

- `Mayfield, Ky.`, `Buffalo, N.Y.`, `D-Calif.` are states; `Wed.` and `Fri.` are days; `the 49ers`; `6ft 2in`; `the 400m hurdles` are meters and
  `10m people` million; `$75/barrel` is per barrel; `1,850 sq. ft.`; `Boeing 737-800`, but pages 727-729; `ISIS-K` keeps the word, `US-led` the letters; `the U.K.'s` has the ending z.
- "Lead singer" and "lead pipes"; capital August is the month; Nice and Reading are the towns after in, from, near, to and before France,
  Pennsylvania. The close of trading, take a bow, a largemouth bass, two does and a buck, live-streamed.

Tried and dropped, because the words not read got no better or got worse: more prefixes (in-, tri-, mono-, epi-, para-, iso-), -an, -ry, -ive, -let, -or, ə for ɪ in
-ility and -ity, ɪŋk split at the prefix (in-), Ukrainian names in -ivka, the stress of -ian names other than -onian.

What is left of the errors in the read part: words through the letter-to-sound model (4,700 words, 2,000 names), readings of the lexicon that
differ (4,700; 460 of them the British form in the list, 1,350 only ɪ / ə), and derived words (about 900). The model is unchanged; a better
one would have to be trained. In running text: "bow and arrow" can get the bow of a ship, a verb after a plural noun can get the noun's stress
(sales increase).

Speed (first version of the rules): 249,000 words of running text take 0.30 s of CPU time before and after; the 80,995 list words, two fifths of them unknown, 9.9 s and 9.5 s.

## Earlier

What changed on 2026-10-23 (`tools/en_convert.py`): CMUdict writes most
unstressed vowels as `AH0`; espeak and Wiktionary distinguish `ɪ`/`ᵻ` from `ə`
by spelling. The converter now aligns the vowel phones with the word's vowel
letters and picks the symbol espeak uses for that spelling (written *i* → `ɪ`,
*-age* → `ɪʤ`, *-et/-est* → `ɪ`, *-ed/-es* → `ᵻ`, pretonic *re-/de-/be-* → `ᵻ`,
initial unstressed *a-* → `ɐ`, *un-* → `ʌn`, *-ual* → `uːə`, single primary
stress per word). The rules were chosen from the table `tools/en_reduced.py`
prints; nothing from espeak is stored. Also new: `Dr. Mr. Mrs. St. Jr. Prof.
vs. etc.` expand without a pause, `5th / 21st` read as ordinals, `$5.50` reads
"five dollars and fifty cents".

Remaining disagreements with Wiktionary (`tools/en_diff.py` → `build-data/en_diff.tsv`):
0.7% of frequency mass where espeak matches the gold and we don't (mostly
medial *-i-* before *-ty/-ster/-lar*, where Wiktionary writes `ə`), 1.5% where
neither does (largely Wiktionary notation: `feəmli`, `θeɪŋk`, `bɪdnɪs`), 1.7%
where espeak is wrong and we are right.

## 2026-12-25: frequent words

- `Rs 500` is five hundred rupees.

## 2027-01-01: words, short forms and loans

- About 300 short forms in small letters said by letters, 37 words typed without their apostrophe, 151 names and new words (`src/en_small.rs`, `data/en_words.tsv`).
- Australian weak vowels, Canadian raising; British *united*, *superb*.

WikiPron, development words (64,584; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 70.7% | 94.1% |
| now | 70.7% | 94.1% |
