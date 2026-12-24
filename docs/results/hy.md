# Armenian, Eastern (`hy`)

Rules only (`src/hy.rs`). The script is close to phonemic; the module is a letter table plus the
Eastern readings of word-initial ե ո, ու, և, a few devoicings, epenthetic schwa in word-initial
and word-final clusters, and espeak's stress. Notation is espeak-ng's `hy` voice (`a`, aspirates
`tʰ kʰ pʰ tsʰ tʃʰ`, `ʀ` for ղ, `ɹ` for ր before a vowel and `r` elsewhere, `ɪ` for յ after a vowel).

## Accuracy vs Wiktionary (WikiPron `hye_armn_e_broad.tsv`)

`tools/eval_acc.py hy --words` on every all-Armenian headword (14 864, uniform), with
`tools/collapse_hy.py` (folds ɑ/a, the r symbols, ʁ/ʀ, ɪ/j). `wordfreq` has no Armenian list, so no
frequency-weighted row.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| all Armenian-script gold headwords (14 864, uniform) | **84.6%** | 2.5% | 81.4% | 3.0% |

The gain over espeak is small. What is missing is unwritten schwa: Armenian never writes the vowel
that breaks a cluster and the gold has it in many medial clusters (`ազնվական` aznəvakan,
`ակնաբուժություն` akənabuʒ..., `ադրբեջան` adərbedʒ), which depends on syllabification and on
the word, not on any simple context. Rules for initial clusters (`քնար` kʰənˈar) and final stop + r
(`ազդր` azdər) are in; medial insertion was tried (stop + n) and lowered accuracy. Other known
losses:

* devoicing before voiceless consonants is lexical in the gold: only before խ ս and after ղ is it
  applied (`աբխազ` apχaz, `աղբ` aχp); final `գ դ ձ ջ բ` are voiced here, the gold lists both
  variants for many words;
* the glide in `իա` / `եի` hiatus (`ագրեսիա` aɡresja vs aɡresia in the gold) differs between entries;
* loan words.

## Stress

espeak's placement, measured on 3 000 headwords: `ˈ` on the last syllable, `ˌ` on every odd syllable
(1st, 3rd, ...) before the penultimate. The epenthetic schwa does not count as a syllable.

## 2026-12-22: Wiktionary IPA with stress marks

The WikiPron files drop the stress marks, so stress was unmeasured until now. This set is the IPA of the Armenian entries of en.wiktionary
(kaikki.org dump, CC BY-SA, evaluation only, not in the repository), split by sha256(word) % 5: bucket 0 is test, scored once on this date,
the rest is dev, which the rules were tuned on. Words: through `tools/collapse_hy.py`. Stress: position of the stressed vowel, words of two
or more syllables whose entry marks it. Where this section and the text above disagree, this section is the current state.

| set | system | words right | stress right |
|---|---|---|---|
| dev (14,319 words, stress on 13,005) | before | 87.3% | 96.4% |
| dev (14,319 words, stress on 13,005) | after | 95.2% | 97.7% |
| dev (14,319 words, stress on 13,005) | espeak-ng | 81.2% | 96.2% |
| test (3,518 words, stress on 3,235) | before | 88.3% | 96.5% |
| test (3,518 words, stress on 3,235) | after | 94.4% | 97.6% |
| test (3,518 words, stress on 3,235) | espeak-ng | 82.7% | 96.3% |

Only the readings tagged Eastern. The gain is the schwa template (which cluster takes an unwritten ə), the roots whose բ դ գ ձ ջ are
aspirated, and the article -ը staying unstressed (the old engine stressed it in every definite noun, espeak does not).

### Western Armenian (`hyw`)

New: the same rules with the Western values of the stops (տ d, դ tʰ), ʏ for իւ, and the classical spelling (լեզուն, արուեստ, դիւրին, final silent յ).
On the entries tagged Western:

| set | words right | with the Eastern rules | stress right |
|---|---|---|---|
| dev (13,725) | 94.3% | 27.4% | 97.8% |
| test (3,335) | 94.0% | 26.3% | 97.8% |

There is no espeak voice for it. Numerals are read with the Eastern words, but միլիառ and զերօ. An initial յ is h (յառաջ), which is wrong in recent loans (յասաման);
a verb in one written vowel + յ keeps the j (ծնայ).

## Endings after digits and quotation marks (2026-12-23)

The ordinal ending after a grouped number (`1 000-րդ`) is read with the whole number (հազարերորդ), an ending after a closing quotation mark (`«...ներ»-ն`)
with the quoted word, and a Roman numeral before դար as an ordinal. Ordinal ending -րդ: Unicode CLDR `common/main/hy.xml`.

## 2026-12-23

- `արբանյակ` keeps its b (Wiktionary, Eastern Armenian /ɑɾbɑˈnjɑk/); the roots of `արբել` have pʰ.

## 2026-12-23: abbreviations, compounds

Source: Y. Avetisyan, Bulletin of Yerevan University, Philology 2016/3, on the decisions of the language council
(journals.ysu.am/index.php/bulletin-ysu-philology/article/download/6560).

- Capitals read by letters have ə after each consonant: `ԱՄՆ` ˈamənə, `ԽՍՀՄ` χəsəhəm (no ə at the end), and by the same reading `ԵՄ` jemə, `ԵՊՀ` jepəhə. They were `ˈamən`, `jˈem`, `jˈeph`.
  `ՄԱԿ`, `ՆԱՏՕ` stay words.
- The second member of a compound keeps je and vo after the linking vowel: `ամենաերկար` amenajerkˈar, `ամենաորակյալ` amenavoɹakjˈal, `բազմաոճ` bazmavˈotʃ. A list of first members in `src/hy.rs`.
- Not written: the weak glide of `գրեի` (greyi), `Անդրեաս`, which the author gives as one of two readings and most word lists leave out.

WikiPron dev (14,236 words): 81.0% before and after.

## Western Armenian, 2026-12-23

- An initial յ is h before ո and ու too: յոյս huɪs, յունուար hunvar, Յովհաննէս. Words in the reformed spelling keep j (յոթ, յուղ, յոգա, յորղան). Source: krapar.org "Armenian Alphabet"
  (յ "h- in initial position"), en.wikipedia "Classical Armenian orthography" (յու- at the start of a word is hu).
- եօ is jo in one syllable (եօթը jotʰə), էօ is œ (the same Wikipedia page).
- ու before a vowel is v after a consonant: Աստուած asdvadz (krapar.org), գրուած, զինուոր. Names and loans keep u (Նիկարագուա, Ռուանդա).
- The stop of եղբայր stays b: the broad transcriptions of Wiktionary have χb in 23 such words of the dev part and χp in 7.
- Words the text pass writes are spelled the Western way: տոլար, եւրօ, միլիառ, զերօ, քիլոմեթր, քիլոկրամ (spellings of hyw.wikipedia; միլիմեթր, սանթիմեթր and խորանարդ are formed after
  them), units after a number, `Տիկ. Տոքթ. Պրն.` before a name, dates as `12 Մարտ 2020`.
- Not done: the ə of spelled acronyms (ԱՄՆ), for which no Western source was found.

Wiktionary words tagged Western, dev part (13,684 single words): 94.7% before and 94.8% after, three words more and none lost. The list is mostly in the reformed spelling, so it
hardly tests these rules; the words that keep u or j were found on it.

## 2026-12-23: faults of the text pass

թ. after a year is թվական; 2 takes a ս before a case ending (12-ին տասներկուսին); `$25-ով` 25 դոլարով.
