# Punjabi (`pa`, Gurmukhi)

Rules only (`src/pa.rs` on `src/indic.rs`). Notation is espeak-ng's.

## Rules

* Tone is written with Chao letters (`˥ ˩`). `ਘ ਝ ਢ ਧ ਭ` are voiceless unaspirated word-initially with
  LOW `˩` on the next vowel (`ਘਾਤ kaː˩t`); medially they are plain voiced with HIGH `˥` on the vowel before (LOW on the stressed vowel if that comes after them, see below)
  (`ਸੋਧਣਾ soː˥dɳaː`); a medial / final `ਹ` and `੍ਹ` is silent with HIGH `˥` on the vowel before
  (`ਇਹ ɪ˥`, `ਕਾਹਵਾ kaː˥ʋaː`); an initial `ਹ` stays `ɦ`, no tone.
* Notation: one contour, written right after the tone-bearing vowel. In the 263 tone-marked gold words the
  tone follows a vowel in 220 of 276 marks (the rest follow a coda consonant), so vowel-final is the majority.
  Contours in the gold are lexical and scattered (`˥` 62, `˦` 53, `˩˥` 42, `˨` 34, `˩` 33, `˥˩` 31); written here is the
  most frequent single contour of each class, which also scores best strictly: `˩` (low) and `˥` (high). The gold's
  class split follows the rules in the majority (initial aspirate: low 47 / high 17; `ਹ`: high about 75%;
  medial aspirate: high 31 / low 22).
* `ੱ` (addak) makes the next consonant long, `ੰ` (tippi) a nasal after it (next section); elsewhere `ੰ` / `ਂ` are the homorganic nasal before a stop and
  nasalise the vowel elsewhere; `ਁ` nasalises.
* Schwa: final dropped, medial dropped left to right in VC_CV (never in the first syllable, never straight
  after a dropped one). Nukta letters `ਸ਼ ਖ਼ ਗ਼ ਜ਼ ਫ਼ ਲ਼ ੜ` = `ʃ x ɣ z f ɭ ɽ`. Stress by weight (two sections down).

## 2026-12-23: tippi, two schwas in a row, ਹ before a last consonant, weight of the first syllable

* A tippi before `ਨ` or `ਮ` doubles it (`ਕੰਨ kənː`, `ਕੰਮ kəmː`; were `kə̃n`, `kəmm`), but not after a long vowel (`ਕਾਨੂੰਨ kaːnũːn`); before `ਯ ਰ ਲ ਵ` it is a nasal
  consonant (`ਸੰਯੁਕਤ sənjʊkət`). en.wikipedia.org/wiki/Gurmukhi, table of the nasal signs. A bindi before `ਵ` only nasalises (`ਗਾਂਵਾਂ`).
* An addak before a letter with a dot doubles that letter: `ਇੱਜ਼ਤ ɪzːət` (was `ɪdʒzət`).
* Two inherent vowels in a row, C ə C ə C + vowel: the first is dropped (`ਬਦਤਮੀਜ਼ੀ bədtəmiːziː`), but the second when the consonant between is a nasal,
  `ਰ` or `ਲ` after an obstruent (`ਖ਼ਬਰਦਾਰ xəbəɾdaːɾ`, `ਮਗਰਲਾ məɡəɾlaː`; 7 words of the part read for it, 1 against), and in the future ending (`ਕਰਨਗੇ kəɾənɡeː`).
* `ਹ` between a long vowel and a last consonant is lost with its vowel: `ਬਾਹਰ baː˥ɾ`, `ਅਠਾਹਠ əʈʰaː˥ʈʰ` (8 words of the part read for it, 1 against; it cost one word of the part kept aside).
* Tone and stress: M. R. Bhardwaj and N. Singh (next section) say that the tone is **always** on the stressed syllable (page 12), and show it a whole syllable away from the
  old aspirate: `/ਭੁਗਤਾਨ/ [ਪੁਗ↘ਤਾਨ]`. So what was wrong in `ਧੰਨਵਾਦ` and `ਬੁੱਧਵਾਰ` was the stress, which now goes by weight, as described for Majhi Punjabi by R. Dhillon (2007, 2010) and given in
  E. Kumaran, "Adjustable word edges and weight-sensitive stress" (AMP 2022; lingbuzz.net/lingbuzz/007070, section 3). A syllable is light (short vowel), heavy (long vowel, or short
  vowel + consonant) or superheavy (one consonant more). Two syllables: the last if it alone is superheavy (`nəˈʃaːn`, `ਭੁਗਤਾਨ`, `ਪੰਜਾਬ`), else the first. Three: a superheavy one before the last;
  else the second if the last two are heavy (`ਪੰਜਾਬੀ pənˈdʒaːbiː`, was on the first; `ਸਰਕਾਰੀ`, `ਕਹਾਣੀ`); else the first (`ˈməŋɡəlʋaːɾ` "Tuesday" is an example of the source).
  So the days are all alike: `ਸੋਮਵਾਰ ਮੰਗਲਵਾਰ ਬੁੱਧਵਾਰ ਵੀਰਵਾਰ ਸ਼ੁੱਕਰਵਾਰ ਸ਼ਨੀਵਾਰ ਐਤਵਾਰ` on the first syllable, `ਸਨਿੱਚਰਵਾਰ` on the second, by weight and without a rule for `ਵਾਰ`.
  * The source speaks of stems of two and three syllables. Not in it, and inferred here:
    * the endings `-ਵਾਂ -ਵੀਂ` after a long vowel are not counted (`ਭਾਸ਼ਾਵਾਂ`); verb endings are counted like syllables of the stem (`ਜਾਵੇਗਾ dʒaːˈʋeːɡaː`);
    * `ੀ ੂ` before a vowel are light, open or closed (`ਪੰਜਾਬੀਆਂ`, `ਯੂਨੀਅਨ ˈjuːniːən`), after the source's own example `ˈʃɔʈiaa`;
    * `ਉ` after a vowel closes its syllable (`ਬਣਾਉਂਦਾ bə.ɳaːʊn.daː`);
    * the division of syllables: the last consonant opens the next syllable, a stop with `ਰ ਲ` as a whole after another consonant (`əŋ.ɡɾeː.ziː`); a nasal sign before a stop closes its syllable;
      the `ਹ` of `ਨ੍ਹ` does not count;
    * three syllables with a light one at the end: the second when the first is light and the second heavy, else the first;
    * a superheavy last syllable after a light one has the stress in three syllables (`ਪਰਿਵਾਰ`, `ਇਨਕਲਾਬ`), after `ਇਤਿਹਾਸ` of Bhardwaj and Singh; light + heavy + superheavy, which the source says
      does not occur, has the first (`ਸ਼ਨੀਵਾਰ`);
    * longer words go by the same steps (`ਪਾਕਿਸਤਾਨੀ paːkɪsˈtaːniː`); our own step is that before a light and a heavy syllable at the end the last heavy one has it (`ਯੂਨੀਵਰਸਿਟੀ juːniːˈʋəɾsɪʈiː`);
    * `ਚਾਹੀਦਾ ਚਾਹੀਦੀ ਚਾਹੀਦੇ` have the first syllable, against the rule and without a source.
  * Where Bhardwaj and Singh mark another syllable they are followed in `ਇਤਿਹਾਸ` (last), not in `ਝਟਕਈ`, `ਝੜਵਾ` (they have the second).
  * The tone goes to the stressed vowel when the aspirate is in that syllable or the next one to it, which is as far as their examples go (`ਭੁਗਤਾਨ`, `ਸਮਝ sə˥mədʒ`, was `səmə˥dʒ`); farther off it stays
    at the aspirate (`ਸੱਭਿਆਚਾਰ`, `ਸੱਭਿਆਚਾਰਕ` both `sə˥bː-`). A silent `ਹ` right before the stressed vowel gives that a low tone, as in their `/ਕਹਾਣੀ/ [↘ਕਾਣੀ]` (`ਤੁਹਾਡਾ tʊaː˩ɖaː`, was `tʊ˥aːɖaː`; Wiktionary has
    the same in `ਤੁਹਾਨੂੰ`). A silent `ਹ` after the stress keeps its high tone in place (`ਬਾਦਸ਼ਾਹ`).
  * Wiktionary marks no stress; the place of its tone marks fits as often as before (broad list 113 of 179 tone-marked words, narrow 109 of 164). Leaving the tone next to the aspirate in every word
    fits the narrow list better (114 of 164), but contradicts both sources.
  * In the text used for the check (2 438 different words of Wikipedia) stress, tone or vowels change in 411 words, 10% of the running words; a tone mark or a vowel changes in 59 of them.
* 2026-12-24: after `ਸ ਸ਼` a nasal does not keep the vowel before it when a vowel ending follows (`ਕਮਿਸ਼ਨਰਾਂ kəmɪʃnəɾãː`, `ਬਦਕਿਸਮਤੀ bədkɪsmətiː`, `ਦੁਸ਼ਮਣੀ`; the second rule above had made them `ʃən`, `səm`); in
  compounds it does (`ਰੋਸ਼ਨਦਾਨ ɾoːʃəndaːn`). A stem in `-ਨਰ` keeps its last vowel (`ਪਾਰਟਨਰ paːɾʈnəɾ`, `ਪੈਨਸ਼ਨਰਾਂ`). No vowel before a stop with `੍ਰ` (`ਸੰਸਕ੍ਰਿਤ sənskɾɪt`, `ਆਸਟ੍ਰੇਲੀਆ aːsʈɾeːliːaː`, both were
  with `sə`). The first two rest on these words only, without a source.

In `tools/collapse_pa.py` a vowel right before a nasal consonant counts as nasal by itself (`ãːn` = `aːn`; the same table: a bindi there is the consonant, "may also secondarily
nasalize the vowel") and the glide in `ɪjaː` is not counted. Development part, two thirds read word by word, one third kept aside; that third was scored with every candidate too, so both columns are development figures:

| `pan_guru_broad`, tone dropped | read (694) | kept aside (385) |
|---|---|---|
| before | 86.7% | 84.4% |
| new fold alone | 89.6% | 86.5% |
| new rules | 90.6% | 87.3% |
| tone class and place counted, before (new fold) | 85.3% | 82.3% |
| the same, new rules | 86.5% | 83.1% |

| `pan_guru_narrow`, tone dropped | read (580) | kept aside (314) |
|---|---|---|
| before | 78.1% | 77.4% |
| new fold alone | 86.4% | 84.1% |
| new rules | 88.8% | 84.4% |
| tone class and place counted, before (new fold) | 81.4% | 81.8% |
| the same, new rules | 82.8% | 82.2% |

On the narrow list most of the gain is the fold: 66 words, nearly all a nasal vowel before a nasal consonant, 7 the glide. The older joins of the fold (`ɖ` = `d`, `ʈ` = `t`, `ɳ` = `n`, `ɽ` = `r`, all length) hide more than that.

Left: `ਆਪਣਾ` (short first vowel in Wiktionary, no source for it), reduced vowels at the end, loans with a cluster (`ਅਰਥ ਗਰਮ ਤਖਤ`: the list has both), `ਕਿਉਂ ਘਿਉ` with `oː`.

## 2026-12-23: the tone sits on the stressed syllable

A voiced aspirate (or `੍ਹ`) before the stressed vowel leaves a low tone on that vowel, one after it a high tone on the vowel before: `ਸੁਧਾਰ sʊdˈaː˩ɾ`, `ਸੰਭਾਲ਼ səmbˈaː˩ɭ`,
`ਭੁਗਤਾਨ pʊɡtˈaː˩n`, but `ਸਾਧੂ sˈaː˥duː`, `ਲਾਭ lˈaː˥b`. Source, in Punjabi: M. R. Bhardwaj and N. Singh, "ਪੰਜਾਬੀ ਬੋਲੀ ਦੇ ਕੁਦਰਤੀ ਸੁਰ ਤਾਲ" (punjabi-kavita.com, page 12).
The place of the stress was inferred here from its examples; the section above replaces that by a described rule. `੍ਹ` at the end leaves no schwa (`ਪੜ੍ਹ pˈə˥ɽ`); an addak before a vowel letter is silent (`ਗਵੱਈਆ`).

| Wiktionary, development part, 1 079 words | before | after |
|---|---|---|
| tone dropped | 85.5% | 85.9% |
| tone class and place counted | 81.5% | 81.7% |
| the same, the 179 words with a tone mark | 57.0% | 58.7% |

## 2026-12-22: vowels next to a lost ਹ

`-ਹਿ` is `ɛː` (`ਸ਼ਹਿਰ ʃɛː˥ɾ`), `-ਹੁ` `ɔː` (`ਬਹੁਤ bɔː˥t`), `ਿਹ` `eː` (`ਇਹ eː˥`), `ੁਹ` `oː` (`ਉਹ oː˥`), all with the high tone; `ਹ` is read before a long vowel (`ਬਿਹਾਰ bɪɦaːɾ`), but not after `ੁ`.

| set | before | after | espeak-ng |
|---|---|---|---|
| Wiktionary, all 1 360 (tuned on), tone dropped | 83.2% | 85.6% | 32.1% |
| the same, tone class of the word (high / low / none) | 93.2% | 94.4% | not measured |
| schwa slots of a dictionary list, test (4 384 words, scored once), all / medial | 91.1% / 91.5% | 91.1% / 91.5% | not measured |

The dictionary list comes from the data of Arora et al. 2020 (evaluation only). Words with `ਹਿ ਹੁ ਿਹ ੁਹ` are left out of it, because the output has one
vowel where the list has two slots; so it shows only that nothing else moved. No open tone lexicon was found.

## Accuracy vs Wiktionary (WikiPron `pan_guru_broad.tsv`, 1 360 words after the letters-only filter)

`tools/collapse_pa.py` (tone dropped unless `PA_TONE` is set) drops the gold's reduced schwa (`ə̆`, `ᵊ`), length and centring
marks, and merges `ɑ/a/ä`, `ɪ/i`, `ʊ/u`, `ɦ/h`, gemination spelled `ː` or doubled.

| set | word acc | PER |
|---|---|---|
| all gold words, uniform (2026-12-23) | 86.0% | 4.0% |
| espeak-ng (no Punjabi tone or devoicing rules) | 32.1% | 26.8% |

Tone-aware scores (`PA_TONE=class`: tone class L/H counted at the vowel before it; `PA_TONE=strict`: exact
contour and position as written), on all 1 360 words and on the 227 distinct tone-marked gold words:

| score | all: ours / espeak | tone-marked 227: ours / espeak |
|---|---|---|
| tone dropped (`PA_TONE` unset) | 85.6% / 32.1% | 77.5% / 6.6% |
| tone class + position counted | 81.3% / 31.8% | 56.8% / 4.4% |
| exact contour counted | 76.2% / 31.8% | 26.0% / 4.4% |

Rules tuned on this list; no held-out split (see below); no frequency list exists for Punjabi in wordfreq.

Weak: the gold's contours are lexical (strict score 26.0% on tone words); the medial `ਹ` rule and the `ਅ` + C + C
schwa pattern are lexical in the gold (`ਅਹਾਰ` keeps `h`, `ਅਹਿਣ` loses it); a bindi after a long vowel is
both a nasal vowel and a consonant in the gold, the rules always emit the consonant before a stop.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py pa --all`).

`ਕ਼` is `q` (`ਕ਼ਿਸਮ qɪsəm`), joining the other nukta letters; `ˈ` is written before the first vowel.

## Numbers and symbols

`cardinal()` returns real number words (Indian system with Punjabi's 0-99 list, `ਸੌ`, `ਹਜ਼ਾਰ`, `ਲੱਖ`, `ਕਰੋੜ`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.
