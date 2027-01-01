# Finnish (`fi`)

Rules (`src/fi.rs`), no lexicon. One small optional model, `fi-ctx.g2p`, decides
whether the verb forms that are ambiguous in the sentence (antaa, käy, tee, halua ...) lengthen
the next consonant; it is not in the wheel (share-alike chain, see [data files](../data-files.md)), and
without it these forms never do. Notation follows espeak-ng's `fi` voice
with one deliberate exception: length is written `ː` on every long vowel and
every long consonant (see "Notation change" below); pronunciations follow the
standard language as transcribed by Wiktionary and go beyond espeak on
compounds, loanwords and sandhi.

## Notation change: length is `ː` everywhere

Until this change a long stop was `kː`/`tː`/`pː`, but every other long
consonant was written twice (`ss ll mm nn rr ŋŋ`), and a boundary gemination
of a non-stop was appended to the end of the previous word (`ˌoleh hˈyvæ`).
Now every long consonant is the consonant plus `ː`, inside words and at word
boundaries:

| case | before | now |
|---|---|---|
| long sonorant / fricative | `pˈallo kˈissa kˈeŋŋæt` | `pˈalːo kˈisːa kˈeŋːæt` |
| long stop, long vowel | `kˈukːa jˈæːtelø` | unchanged |
| boundary gemination, stop | `tˈule tːˈænne` | unchanged |
| boundary gemination, other consonant | `ˈantaːh hˈænelle` | `ˈantaː hːˈænelːe` |
| enclitic gemination | `tˈulehhan kˈenellˌekːæːn` | `tˈulehːan kˈenelːˌekːæːn` |
| same consonant on both sides of a compound seam | `…tt…` | `…tː…` (one long consonant) |
| affricates `ts`, `tʃ` | unchanged | unchanged, never `ː` |

Measured on all 155,032 Tatoeba sentences (`tools/fi_boundary.py`,
`tools/eval_acc.py` unchanged): the scorer collapses `Cː` and `CC`, so WikiPron
word accuracy (99.5% top list, 99.3% all words), PER and the boundary-gemination
precision/recall are identical to the previous notation. Per sentence, with
spaces and stress marks deleted and every doubled consonant rewritten as `Cː`,
the old and new outputs are equal on 155,032 of 155,032; 89,116 sentences
(57.5%) and 155,162 of 769,876 tokens (20.2%) are written differently, and
the only token-level differences that are not a plain `CC` -> `Cː` rewrite are
the 23,904 boundary geminates that moved to the next word and a handful of
triple consonants at compound seams (`lll` -> `lː`). No token contains a
doubled consonant phone or `ːː` any more. Every other language's output is
byte-identical on 30,000 Tatoeba sentences each.

**Version 0.2.0 changes the public output for Finnish. Models trained on the
doubled notation need the earlier release (0.1.x) for Finnish**: a model that learned `ss` will read `sː` as a different symbol.
Exact-string agreement with espeak drops by design, 96.7% -> 81.3% on the
14,638 words of the top list below (nearly all of the loss is `ll ss nn mm`).

## Accuracy vs Wiktionary (WikiPron `fin_latn_broad.tsv`)

`tools/eval_acc.py fi` with `tools/collapse_fi.py` (strips stress, the
non-syllabic mark on diphthong offglides, boundary-gemination `ˣ`, espeak's
allophonic `ɪ`, the `ɑ/a` and `ʋ/v` symbol choice, the predictable nasal
place before k/p; keeps vowel and consonant length).

| set | polyg2p word acc | polyg2p PER | espeak word acc | espeak PER |
|---|---|---|---|---|
| top 20k frequent words in the gold, frequency-weighted (14 638 words) | **99.5%** | **0.2%** | 99.5% | 0.2% |
| same list, lower-case words only, uniform weights (13 210 words) | **99.4%** | **0.1%** | 99.2% | 0.2% |

Finnish spelling is phonemic, so both systems are near the ceiling. The
frequency-weighted set is dominated by tokens the gold reads as bare sounds
(`t` -> `t`, `i` -> `i`, `ä` -> `æ`), lower-case initialisms (`oy`, `wlan`)
and English words; we read letters by their names (`teː`, `iː`) and expand
abbreviations (`esim.` -> esimerkiksi), which the gold counts as errors. On
ordinary words the remaining differences are a handful of loanwords.

Misses on the lists: 99 -> 96 (top list), 1,210 -> 1,167 (all 168,814 words)
after the letter rules below. Gains: `ng`+r is a short `ŋ` (kongressi,
gangreeni, 20 of 20 gold words), `th`/`gh`/`ph` in loans, `WC` read with
`veː`. Losses: `ph` is always `f`, which the gold does not do in four rare
words (hiphop, apheli, Ghana, ghanalainen).

Exact-string agreement with espeak on the same words was 96.8% before the
notation change and is 81.3% after it (espeak doubles sonorants and
fricatives, we write `ː`); before it, nearly all of the rest was secondary
stress in compounds (see below).

## What the module does

- **Segments**: `a e i o u y ä ö` -> `a e i o u y æ ø`, doubled vowel ->
  `ː`, the 18 diphthongs (`ai ei oi ui yi äi öi au eu iu ou ey iy äy öy ie uo
  yö`) as vowel pairs, everything else hiatus; `aii` -> `a|iː`, `aai` ->
  `aː|i` (as espeak). Every long consonant is the consonant plus `ː` (`pː tː kː
  bː dː ɡː sː lː nː mː rː`), `ng` -> `ŋː` (before a
  consonant `ŋ`: englanti), `nk` -> `ŋk`, `n` before p/b -> `m` and before
  k/g -> `ŋ` also across compound seams (`eteːmpæin`, `suomeŋkielinen`).
  Loan letters: `c` -> `s` before e/i/y else `k`, `ck` -> `k`, `q(u)` ->
  `k(v)`, `w` -> `v`, `x` -> `ks`, `z` -> `ts`, `š ž` -> `ʃ ʒ`, initial
  `sh`/`ch` -> `ʃ`/`tʃ`, `å` -> `o`. Apostrophes are syllable boundaries
  (`vaa'an` -> `vaːan`).
- **Unstressed i**: espeak writes a short or long `i` nucleus without stress
  as `ɪ`/`ɪː` (`hˈelsɪŋkɪ`, `nˈækemɪːn`); diphthongs keep `i`. We do the same.
- **Stress**: `ˈ` before the first vowel. Secondary stress follows espeak's
  weight-sensitive alternation, reverse-engineered from 14k words: it falls
  on the third syllable, moves to the fourth when the third is light and the
  fourth heavy (`ˈeuroːpːalˌainen`, `tˈodennækˌøisestɪ` in espeak), skips
  two light syllables before a non-final heavy one (`ˈitalɪalˌainen`), then
  repeats every second syllable and never lands on the last (`vˈuosɪtuhat`
  gets none in espeak). Heavy = long vowel/diphthong or closed syllable.
  espeak's explicit rule that the vowel before word-final `-lla` (a/e/i +
  lla, e + llä) is unstressable is replicated (`kˈaverɪlla` vs
  `kˈaverˌissa`).
- **Compounds** (where we deliberately differ from espeak): the stress
  pattern restarts with `ˌ` at a compound boundary, found by (a) numeral
  morphemes (`kˈaksɪkˌymmentævˌiːsɪ`), (b) hyphens, (c) a vowel-harmony
  violation, which proves a boundary between the last front/back vowel and
  the first vowel of the other class — the candidate onsets in that stretch
  are scored (both parts at least two syllables, a legal onset, plausible
  final letter, hiatus before a full vowel, ties to the left), so
  `yhteis|kunta`, `lämpö|tila`, `käsi|kirja`, `ammatti|yhdistys`,
  `varain|ministeriö`, but no split in `olympia`, `fysiikka`, `marttyyri`;
  (d) a list of ~170 frequent first elements audited against the 20k most
  frequent words (`maailman`, `yhteis`, `epä`, `yli`, `ulko`, `työ`,
  `talous`, ...). The remainder after a listed stem must look like a word
  (four letters, a vowel, legal onset) and not like a suffix (`-inen`,
  `-isesti`, `-lainen`, `-mainen`, `-stää`); one-syllable stems (`pää maa
  jää puu kuu tie yö`) only split before a known second element.
- **Function words**: `ja on ei se hän tai en et ne he vai me te` carry no
  stress; pronouns `minä sinä` and the forms of `olla`/`lienee` only `ˌ`,
  as in espeak's dictionary.
- **Sentence pass (`join`)**: boundary gemination (*loppukahdennus*) in
  the next word's initial consonant, a stop or not, gets `ː`
  (`tˈule tːˈænne`, `ˌole hːˈyvæ`). Which word triggers it depends on context (for the ambiguous verb forms `fi-ctx.g2p` decides, see [heteronyms](../heteronyms.md#finnish-boundary-gemination)), following the
  Wiktionary appendix on Finnish pronunciation (final gemination: nominals in
  `-e`, allative, first infinitives, connegatives, 2nd-person imperatives,
  adverbs in `-itse/-nne/-sti/-lle`):
  - always: `-lle`, `-tse`, `-nne` (not the possessive: *talossanne*), `-e`
    nominals (kone, perhe, lause; not the diphthong `-ie`, not loans with a
    foreign letter near the end, not nukke/saame compounds), adverbs in
    `-sti` by shape (`sti_adverb`: nopeasti, yleisesti, normaalisti; not
    turisti, eversti, past tenses varasti, pelasti), `-da/-dä` after a long
    vowel, diphthong or `h` and `-ta/-tä` after consonant + short vowel in
    three or more syllables (saada, tehdä, haluta), ~45 unambiguous
    imperatives and ~360 first infinitives that cannot be a finite verb
    (`src/fi_verbs.rs`);
  - only as an infinitive (`Trigger::Infinitive`): the 606 verbs whose
    infinitive is spelled like the 3rd person singular (antaa, pitää,
    tietää, auttaa, puhua, ...). They geminate only when a governing verb
    (voida, saada, täytyä, pitää, haluta, osata, aikoa, yrittää ...) stands
    earlier in the clause, at most six words back, with no pause or clause
    conjunction between: `Voisitko antaa hänelle` geminates, `Hän antaa
    meille` does not;
  - only as an imperative or connegative (`Trigger::Imperative`): käy, juo,
    syö, vie, luo, tee, muista, avaa, saa, jää, voi, osaa ...: after a negative
    verb within four words (`en voi tehdä`, `ei saa tulla`, `Se ei käy
    päinsä`), clause-initially, or after `ja/tai/sekä` when the clause opens
    with such an imperative; not otherwise (`Tomi käy kirkossa`).
  `kolme`, `itse` (alone) and `nukke` do not geminate (VISK § 34 — cited from
  the planning notes, the page returned 403 and was **not read**; unverified).
  The `-e`, `-sti` and `-da/-ta` rules are the part that would need a real
  morphological analysis: they are decided by spelling. The rule tables are
  generated from the gold by `tools/fi_boundary.py build` (words whose every
  gold entry carries `ˣ`, wordfreq Zipf >= 3.0) and measured with
  `tools/fi_boundary.py eval`.
  Word-final `n` -> `ŋ`/`m` before k/p (`mˈennæːŋ kˈotɪːn`), as espeak. `-lle`
  + enclitic geminates the enclitic (`kˈenellˌekːæːn`, `sˈillekːɪn`);
  imperative + enclitic inside a word (`otapa` -> `ˈotapːa`, `tulehan` ->
  `tˈulehːan`).
- **Numbers and normalisation** (`prenormalize`, `expand_token`):
  - cardinals as one orthographic word below a million
    (`kaksisataakolmekymmentäviisi`), `miljoona/miljoonaa`, `miljardi`,
    `biljoona`, `triljoona`; decimal `pilkku`; beyond a language's scale words
    digit by digit instead of a panic (shared `num.rs`);
  - a space as the thousands separator (`2 300 000`, `100 000 euroa`) is one
    number, also after `, ` `. ` `: ` when a word precedes (`auton, 20 000
    euroa`, `Hinta: 1 000 euroa`, `tuli. 2 000 ihmistä`); not when a leading
    zero or more digits follow (phone numbers), after another number and a
    space (`1 2 000`), or in a short list (`3, 2 000`: a digit run directly
    before the comma or colon, or a 1-2 digit run before the period, keeps the
    old digit-by-digit reading); minus sign (`-5` -> miinus);
  - inflected numerals written with a colon: `5:ssä` -> viidessä, `25:n`,
    `3:lla`, `300:aa`, `7:ään`, `2:ksi`, ordinals `5:s`, `3:nnessa`;
  - ordinals before a lower-case word: `5. luokka`, `12. joulukuuta`,
    `5. kerroksessa` (the nominative: no case is
    guessed from the noun's ending any more, `5. kerroksessa` -> viides kerroksessa); `Olen 25.` and `3.5.` stay cardinal / decimal;
  - dates `24.12.2023`, `24.12.` (day ordinal, month partitive, year
    cardinal), clock times after `klo`/`kello` (also `Kello on 9.05` and the
    second time of a range, `klo 9.05–10.15`) and `14:30` with a colon
    (`14.05` -> neljätoista nolla viisi); a bare `9.05` without a clock word is
    a decimal; a score `3:2` is read `kolme kaksi`;
  - `25 %:n` -> prosentin, `20 m2`/`5 m3` -> neliömetriä/kuutiometriä
    (also km, cm, mm);
  - units after a number (`5 kg`, `1 km`, `50 km/h`, `25 °C`, `2 h 30 min`)
    and abbreviations with a period (`n. 5 km`, `mm.`, `esim.`, `v. 1995`);
  - abbreviations with a case ending: `EU:n`, `USA:ssa`, `PS:n`, `NATO:n`.
  Rules follow the Kielitoimiston ohjepankki conventions for colon
  inflection, dates and clock times; those pages were **not fetched** while
  writing this, so treat the details (e.g. the `nolla` before minutes below
  ten) as unverified against them.
- **Letters, abbreviations, loans**: letter names (`aː beː seː ... kaksoisveː
  æks yː tset`) for spelling, vowel-less tokens and single letters; ~25
  lower-case initialisms spelled (`oy`, `atk`, `tv`); `W` inside a spelled
  abbreviation is `veː` (`WC`, `BMW`, `www`); ~30 abbreviations expanded
  (klo, esim., jne., ym., ns., tms., vrt., kpl, puh., nro, hra, rva, tri,
  prof., ap., ip.); ~110 English/French/German words and names respelled
  (facebook -> feisbuk, show -> šou, design -> disain, washington ->
  vašinkton, peugeot -> pöžoo), and loans of five or more letters with a case
  ending (`Chicagossa`, `Facebookissa`, `Thaimaassa`).
- **Letter folding**: text is NFC-composed first (`a` + combining diaeresis is
  `ä`); a macron is a long vowel (`Tōkyō`); `ñ` -> nj, `č ć` -> tš, `ő ű`,
  `þ ð ł ı`; any other diacritic falls back to its base letter; `ph` -> f,
  word-initial `th`/`gh` before a vowel (and `thr`) and word-final `th` ->
  t/ɡ, initial `chr`/`chl` -> k; `ng` before r is a short `ŋ` (kongressi,
  sangria).

## Where espeak is wrong and we differ on purpose

- espeak's secondary stress ignores compound structure: `ˈylɪopˌisto`
  (we: `ˈylɪˌopɪsto`), `pˈæːmɪnˌisterɪ` (we: `pˈæːmˌinɪstˌerɪ`),
  `ˈaustralɪan` (we: `ˈaustralɪan`, espeak lengthens the a); where its
  weight rule happens to hit the seam (`lˈentokˌone`, `ˈepæˌonnɪstˌumɪnen`)
  the two agree; number words get espeak's weight pattern
  (`kˈaksɪsatˌaːkolmekˌymmentævˌiːsɪ`) and `25` is read `kˌaksikymmentævˈiːsi`.
- espeak reads `ch` as `kh` (`khˈikaɡo`), `q` as a literal `q`, English words
  letter by letter (`fˈaseboːk`, `ʃˈov`, `dˈesɪɡn`), doubles `m` in
  `sydämen`, and reads `ruoan` as `ruːan`.
- espeak's boundary gemination covers only four suffixes and a short list
  and ignores context; `anna kissalle` and `ei ole paikalla` get it from us,
  `kolme miestä` does not (kolme has no final gemination).
- espeak writes no gemination after connegatives and finite verbs it cannot
  tell from the infinitive; we geminate `en voi tehdä` and not `Tom pitää
  siitä`.

## ie, uo, yö

They are diphthongs in every position (`tˈie`, `kˈoirien`). The gold marks a
diphthong with `̯` on the second vowel; it has a hiatus in a first syllable in
7 of 4,599 cases (`di|edri`, `hi|en`, `i|es`) and later in the word wherever a
compound part or an ending begins (`alku|osa`, `luki|en`, `evaku|oida`) or in a
loan (`terrieri`, `hygienia`). Two alternatives were measured on the half of the
gold selected by `md5(word) % 2 == 1` (9,153 gold-unambiguous
occurrences; rules mined on the other half): R1 = diphthong only in the first
syllable of a word or compound part, R2 = diphthong except before a list of
endings (`-ien`, `-uoida`, `-uoi-`, ...) and the first-syllable exceptions.

| position | n | today | R1 | R2 |
|---|---|---|---|---|
| first syllable | 4,599 | 99.8% | 99.8% | 99.9% |
| later | 4,554 | **91.3%** | 37.4% | 90.5% |

R1 fails because the seam finder (`split_compound`, listed first elements and
vowel harmony) finds a part start in few of the 4,143 later diphthongs of the
gold (`maan|tie`, `aamu|yö`): 31.8% of them. R2's ending list is right on
every word it hits in the gold (`-uoida` 9 of 9, `-uoi-` 24 of 24, `-ien` 9 of 9)
but those are 51 words; the long tail of hiatus is compound seams the finder does
not know. Neither beats the current rule, so it is unchanged.

## Sentence-level measurements

Tatoeba Finnish, 152,906 sentences (`tools/sentence_cmp.py fi`), before ->
after: words that differ from espeak 2.29% -> 3.42%; of those, WikiPron
sides with polyg2p on 1,150 -> 1,214, with espeak on 9,270 -> 13,716,
cannot decide 6,460 -> 10,342. The increase is notation, not error: the gold
holds isolated words, so every sandhi we write (and espeak does not) counts as
"espeak right". Word-level (lexical) differences where espeak is right
dropped 20 -> 8 (before: kellekään 10, kongressi 6, jollekin 3, millekään 1).

Gemination hand-labelled (150 random events per build from the Tatoeba
sample, right = a real boundary gemination in that sentence under the rules
above): origin/main 141 of 150 right (94.0%; the nine wrong are finite verbs
spelled like the infinitive or a past tense: *laulaa loilotti*, *Mies juo
vettä*, *Tom pitää siitä*, *varasti*, *pyydysti*); this branch 150 of 150.
`Trigger::Infinitive`: 99 of 100 right (*tuo kirjailija yrittää sanoa*: finite,
governor six words back). `Trigger::Imperative`: 99 of 100 right (*ei saa lupaa
tehdä*: `lupaa` is the noun). Against the gold `ˣ` mark
(`tools/fi_boundary.py eval`, frequency-weighted): precision 98.2% -> 99.8%
(never-`ˣ` words we geminate after: 1,186 -> 133 types), recall on always-`ˣ`
words 64.4% -> 98.1% in infinitive context (67.7% in finite context, by
design).

Changed output on all 155,032 Tatoeba sentences, origin/main -> this branch:
13,608 sentences (8.8%) and 13,847 of 754,609 aligned words (1.83%) differ.
Gemination added 10,665 words (one event changes two neighbouring words; about
1,700 events are connegative `ei saa / en voi / ei jää / en osaa`, which did not
geminate before), gemination removed 2,934, numbers and abbreviations 670
(567 sentences change token count), letters and notation 145.

## Known gaps

- Compound detection is heuristic: a harmony violation is sufficient but not
  necessary, so all-back or all-front compounds not in the stem list keep
  espeak's weight pattern (`kirjasto`, `vuosikymmen` is caught by `vuosi`,
  `pankkitili` is not). False splits are rare but possible after short
  stems (`maa|ilma` is right, `työ|läinen` is blocked by the suffix list).
- `-e` nominals vs other `-e` words for gemination are decided by
  orthography only; foreign names and loans in `-e` not in `NO_DOUBLE`
  (house, anime, sote) still trigger it. Infinitives are recognised from the
  generated lists plus the `-da/-ta` shape rule.
- Sentence-initial `Anna` is the imperative, never the name (5 of ~340 in
  Tatoeba are the name). `lupaa`, `tapaa` after a negation can be the noun.
  `tulee`, `toivoa` are not governors; after `rakastaa` an infinitive geminates.
- Possessive `-nsA` gemination varies by speaker: only yleensä, tahansa,
  yhteensä, sinänsä, hyvänsä, ympäriinsä are written.
- Length is written as espeak does (`kː pː tː` for stops, doubled letters for
  other consonants); not unified to `ː`.
- `ie uo yö` are diphthongs in every syllable; `iu/eu/ou/ey/iy/äy/öy` in
  non-initial syllables are hiatus for some speakers.
- Wiktionary is inconsistent about `-lle` + enclitic gemination
  (`sillekin` with, `jollekin` without); we always geminate.
- English words not in the respelling table are read with Finnish letter
  values; single vowel letters are read as names (`aː`) where the gold has
  the bare sound.
- Numbers: no Roman numerals, fractions or phone numbers; `1 000 000:n` (a
  spaced number with a colon ending) is not joined; `1 %` reads prosenttia;
  ordinal agreement only for -ssa/-sta/-lla/-lta/-lle/-ksi and
  päivänä/kertana/vuonna; ordinals only below 1,000, case numerals only below
  10^9.

## Numerals of rulers and centuries

`Kaarle XII` is kahdestoista, `Kaarle XII:n` kahdennentoista, `II maailmansodan` toisen; `XX vuosisata` kahdeskymmenes (`src/rulers.rs`). Source: the numerals
are ordinals, https://fi.wikipedia.org/wiki/Roomalaiset_numerot.

## 2026-12-23: faults of the text pass

A case ending after a currency sign joins the noun: `25 $:lla` 25 dollarilla.

## 2026-12-25: frequent words

- `gn` is `ŋn` in `signaali`, `magneetti` and their family, `ɡn` elsewhere (`diagnoosi`).

## 2027-01-01: words, short forms and loans

- *sh*, *y* and loans in compounds (15 entries, development words only).
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).

WikiPron, development words (134,943; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 99.2% | 99.6% |
| now | 99.3% | 99.6% |
