# Swedish (`sv`)

Rules plus a built-in table of ~1 400 frequent irregular words, loans and compound parts
(`src/sv.rs`, no model). Notation follows espeak-ng's `sv` voice; pronunciations
follow Central Standard Swedish as transcribed by Wiktionary, and beat
espeak where the two disagree. An optional lexicon `sv.lex` (WikiPron,
CC BY-SA, built by `tools/sv_lex.py`) is loaded lazily from `$POLYG2P_DATA`.

The package also ships `sv-nst.lex`, about 761 000 word forms and 43 000 names (Boston `bˈɔstɔn`, John `jˈɔn`) of the NST Pronunciation
Lexicon for Swedish (Språkbanken, National Library of Norway, CC0 1.0), converted to this
notation by `tools/sv_nst_lex.py`. It is consulted after the built-in table and `sv.lex`, and
gives the compound splitter its parts. The conversion:

- writes NST's short `e` (NST has no schwa) as the rules here write an e: `ɛ` stressed and before
  the stress, `ə` after it and in the prefix be- (`eftersom` `ɛftɛʂˈɔm`, `sextiofem`
  `sɛkstɪʊfˈɛm`, `president` `prɛsɪdˈɛnt`, `betala` `bətˈɑːla`); in a compound whose members NST
  gives, the stress of the e's own member counts, so a member keeps its standalone vowels
  (`abiturientexamen` `abɪtʉːrɪˈɛntɛksˌɑːmən`, as `examen`);
- leaves out proper names, acronyms and abbreviations, the ABBR rows and the untagged ones read
  longer than they are spelled (`mag` = magister, `utb`, `tis`, `kl`), which were otherwise taken
  as compound parts (`Magnus` `mˈaŋnɵs`, `utbredda` `ˈʉːtbrˌɛda`, `Arktis` `ˈarktɪs`);
- repairs NST source errors found by aligning each spelling with its transcription: four stem
  families that drop a consonant in their compounds (788 `industri-` without the d, 55
  `konsulent`/`konsument`, 75 `ockup-`, 33 `kooperation`), a consonant NST repeats across a
  syllable (`handlande` `hand$land$de`, about 4 500 entries; the `s` before the sj-sound `sx` is not
  such a repeat: `polischef` `pʊlˈiːssxˌeːf`), an `r` written twice before a retroflex (`Arlanda`,
  1 456), `r` + retroflex `s` as one `ʂ` (`marsch` `mˈaʂ`, `särskilja`), or for the sh-sound of
  `bransch`, `match`; picks among an entry's variants the one that matches the spelling (65 words:
  `ignorans`, `ockuperad`); and leaves out 1 816 more entries in which a consonant letter that opens
  a syllable has no sound (`påpälsade`, `iskruvning`), which the rules rebuild from stem and ending
  or compound parts.

Measured on the 2026-12-15 audit sample (1 000 gold words, 250 per frequency band) and on all
5 082 gold words, wheel configuration. "Folded" is `tools/collapse_sv.py` (ə, e and ɛ are one
vowel there); "unfolded" keeps ə, e and ɛ apart. The WikiPron gold has no stress marks, so
neither scorer can check stress.

| band | rules only, folded | with `sv-nst.lex`, folded | rules only, unfolded | with `sv-nst.lex`, unfolded |
|---|---|---|---|---|
| top 1k | 98.0% | 97.6% | 80.8% | 80.4% |
| 1k-5k | 93.6% | 95.6% | 78.8% | 80.4% |
| 5k-20k | 77.6% | 90.4% | 68.4% | 78.4% |
| > 20k | 67.2% | 85.6% | 56.8% | 72.0% |
| PER (all 1 000) | 4.7% | 2.0% | 7.9% | 5.4% |
| all 5 082 gold words | 71.1% (PER 7.4%) | 83.7% (PER 3.9%) | 57.8% (PER 10.8%) | 67.2% (PER 7.4%) |

Most of the gap between the two scorers is the `ə` the rules write after the stress where the
gold has `ɛ` (`Abbe` `ˈabə`, gold `abɛ`), and NST's own conventions (vowel length in unstressed
syllables, `ɔ`/`ʊ`), not reading errors.

## Accuracy vs Wiktionary (WikiPron `swe_latn_broad.tsv`, 5 856 entries)

The built-in table was chosen on this list, so the rows with it are in-sample.

`tools/eval_acc.py sv` with `tools/collapse_sv.py` (strips tone accents
`¹ ²`, consonant length, doubled consonants and narrow detail: ə/e/ɛ, æ/ɛ,
ʏ/y, ʉː/ʉ, œː/øː, retroflex spelling ʈ ɖ ɳ ɭ ʂ vs r + t d n l s, ɧ/ʃ/sx,
ŋk/nk; keeps vowel length and the long/short qualities, which are phonemic).

| set | polyg2p word acc | polyg2p PER | espeak word acc | espeak PER |
|---|---|---|---|---|
| gold words among the top 60k by frequency, frequency-weighted (3 442 words) | **97.9%** | **6.4%** | 95.6% | 11.7% |
| all 5 082 unique gold words, uniform weights | **70.0%** | **8.9%** | 58.5% | 12.5% |
| all gold words with the optional `sv.lex` built from the gold (sanity check only) | 98.3% | 0.4% | | |

The uniform set is dominated by proper names (Kazakstan, Katrineholm,
Blomqvist), bird-name compounds (medelhavstrut, kustsnäppa) and French/
English spellings; the gold itself is noisy there (`dig` → `t i eː`,
`Europa` → `ɛruːpa`, `värsta` → `vɛrsrta`, several entries with tone
diacritics on the vowels).

## What the module does

- **Stress**: `ˈ` right before the stressed vowel, as espeak writes it
  (`bˈɑːra`, `stasxˈuːn`); `ˌ` on the other parts of a compound
  (`ˈansvˌɑːr`, `sxˈøːnheːt`). Default initial; stressed loan suffixes with
  the stressed vowel marked in the table (`tiOn siOn iOn Era Ik Ist Ism Ell
  Ent Ant Ans Ur Yr Ör Ös tEt erI I In It Iv Age Al Är Ess Ett Att É ...`,
  `-On/-Ong/-Ina/-stAn` only in words of three or more syllables),
  antepenultimate stress before `-isk(a) -ium -ien -iker -ia`; unstressed
  prefixes `be-` / `för-` (with the stressed nouns `första, företag, fördel,
  förnamn, ...` in the table); stressed particle prefixes `an- av- in- ut-
  upp- om- på- till- över- under- efter- genom- o- ...` with secondary
  stress on the rest and a stop list (`andra, annan, inte, under, utan,
  ...`); compound tails (`-het -dom -skap -bar -lös -full -sam -dag -tid
  -hus -land -stad -man -bok ...` and place-name tails `-ås -sjö -ö -by
  -hult -borg -berg -holm -torp -vik -sund -näs -ström -kvist -gren`) keep
  their own length under secondary stress. Loans in a + C + V with three or
  more syllables (abonnemang, akademi) are stressed after the first syllable.
- **Vowel length and quality**: stressed vowel long before at most one
  consonant (`tˈɑːla`, `bˈuːk`), short before clusters, doubles, `ŋ`, `j`,
  `x`; long before `rd rn rl` (`bˈuːrd`, `bˈɑːrn`), short before `rt rs`
  except after å/ö/ä/u (`hˈoːrt`, `fˈœʂt` vs `lˈɛːrt`); final single `m`
  short (`rɵm`, `hɛm`), final `n` long except a list (`man kan han hon min
  din sin den en in vän ...`); inflected forms keep the stem's length
  (`sjukt`, `djupt`, `grovt`, `högt`); stop + liquid/nasal/j and `sn`
  clusters from syncopated stems keep it too (`jˈɛːvla`, `fˈoːɡlar`,
  `vˈɑːkna`, `trˈeːdjə`, `vˈiːsnɪŋ`). Long `ɑː eː iː uː oː yː ɛː øː`, long u
  `ʉ` (espeak writes no length mark), short `a ɛ ɪ ɔ ɵ y ɛ œ`; unstressed e
  `ə` after the stress, `ɛ` before it; unstressed o `ʊ` in open syllables and
  in the plural `-or`, `ɔ` otherwise; unstressed u `ɵ`; final `-ö -å -y`
  long even unstressed (Värmdö, Alingsås, Ryssby). `ʊ`/`oː` words that
  escape the rules are in the table (`hon, ost, bott, son, sova, kol, tom`).
- **Consonants**: sj/skj/stj/sk+front vowel/-tion/-sion/-ssion → `sx`
  (espeak's spelling of ɧ), sch/sh/French ge → `ʃ`, tj/kj/k+front → `ɕ`
  (loans `kille kex keps kilo ...` stay k), g+front → `j` (`ge gärna göra`;
  `gel gen genetik ...` stay ɡ, `genre gelé geni gest` → ʃ), stem-initial
  only, so `mage` and `fågel` keep ɡ; dj/gj/hj/lj → `j`; ng → `ŋ`, nk → `ŋk`,
  gn → `ŋn` (lugn, vagn, regn), loan `ng` + vowel → `ŋɡ` (tango, fungera);
  rs → `ʂ` (also across prefixes: `fœʂtˈoː`), rt rd rn rl kept as r + C;
  rg/lg → `rj lj` finally and before e/s (berg, berget, helg, älg; `-rgi`
  loans excepted); b d g → p t k before t and final s (snabbt, lagt, gods);
  x → ks, z → s, c → s before front vowels, cc → ks, w → v, q(u) → k(v),
  tt/ck between vowels → `tː kː`, other doubles single; au → aʊ, eu → ɛʉ,
  ei → ɛj, oo → uː.
- **Lexicon mechanics**: `FUNC` (unstressed function words: `ɔk at deː dɔm
  ɛːr jɑːɡ ...`), `LEX` (irregular and frequent loan words; later entries
  override), lexicon word + native ending (`hotell-et`, `bil-arna`,
  `person-lig`, `-ning -het -skap ...` with the ending's phonemes), and a
  two-part compound splitter over the lexicon (with an optional linking
  `-s-`): `med+arbetare`, `arbets+plats`, `jätte+bra`, `brev+bärare` (the
  last only with `sv.lex`). With `POLYG2P_DATA` set, `sv.lex` (5 053
  WikiPron words converted to espeak notation) is consulted after the
  built-in tables and as a source of compound parts.
- **Numbers**: `noll ett två ... tjugo`, `tjugoett ... nittionio` as one
  word (`ɕˈʉɡʊˌɛt`), `hundra`, `två hundra`, `tusen`, `en miljon`, `två
  miljarder`; decimal separator `komma`. Symbols: % procent, $ dollar,
  € euro, £ pund, & och, + plus, @ snabela, ° grader, = lika med.
- **Letters**: `ɑː beː seː deː eː ɛf ɡeː hoː iː jiː koː ɛl ɛm ɛn uː peː kʉ
  ɛr ɛs teː ʉ veː dɵbəlveː ɛks yː sɛːta` (SVT → `ˌɛsvˌeːtˈeː`).
- **Sentence pass**: none (Swedish has no sandhi espeak models; the
  retroflexion across words, `för sent` → `fœ ˈʂeːnt`, is not applied).

## Where espeak is wrong and we differ on purpose

- espeak drops the r of `rt` (`kort` → `kˈɔt`, `snart` → `snˈɑːt`, `hjärta`
  → `jˈɛta`), reads `de`/`dem` as `deː`/`dɛm` instead of `dɔm`, and `igen`
  as `ˈiːjən`.
- espeak softens g inside words (`fågel` → `fˈoːjəl`, `regn` → `rəŋn`),
  misses the softening in `gift` only by luck, and reads `ange` right but
  `inköp` as `ˈɪŋɕøːp`.
- espeak's stress is often wrong in loans, which also wrecks vowel length:
  `kamera` → `kˈameːrˌa`, `politiker` → `pˈuːliːtˌiːkər`, `natur` →
  `nˈatˈʉr`, `studera` → `stˈʉdeːrˌa`, `förstå` → `fˈœʂtoː`, `universitet`
  → `ˈɵniːvˌɛʂɪtˌeːt`, `antal` → `antˈɑːl`.
- espeak writes long vowels in unstressed open syllables (`radio` →
  `rˈɑːdiːˌuː`, `union` → `ˈɵniːˌuːn`, `skrivit` → `skrˈiːviːt`) and
  short ones in compound parts (`tillbaka` → `tˈɪlbɑːkˌa` is fine, but
  `människor` → `mˈɛnɪsxˌuːr`).
- espeak has no `oo`/`ei`/`cc` handling (`cool`, `Leif`, `acceptera`) and
  reads `rum` as `rˈɵːm`.

## Known gaps

- Compounds without a lexicon part: the second element's long vowel is
  missed when neither part is in the built-in table (`Elfenbenskusten`,
  `alpseglare`); with `sv.lex` many more split correctly. A frequency list
  of compound heads (`data/sv_*.tsv`) would be the next step.
- Short `o`: ʊ vs ɔ (`bott` vs `kom`), and long `o`: uː vs oː (`bok` vs
  `son`) are lexical; the rules default to ɔ/uː with a word list.
- Pretonic vowel length in loans with non-initial stress that no suffix
  rule covers (`semester`, `recept`, `metod`, `teater` are in the table;
  `agat`, `delikat` get initial stress). Final `-i` is always stressed
  (`kemi`, `parti`) which is wrong for `taxi`-type words outside the table.
- `-tion` before a vowel (`internationell`) and `-tial/-tiell` (`potential`,
  `speciell`) are table-driven; `-ie`/`-ia` names (`Jennie`, `Maria`) too.
- English and French spellings outside the table are read with Swedish
  letter values (`case`, `clown`, `croissant`).
- Pitch accent (acute/grave) is not marked — espeak does not mark it either.
- No ordinals, no year reading, no cross-word retroflexion in `join`.
- `eval_acc.py --data` passes the directory to the CLI, but this module
  reads `sv.lex` from the `POLYG2P_DATA` environment variable (the module
  contract has no data-dir parameter for rule-based languages).

## 2026-12-23

*sh* at the start or the end of a name and before a consonant is `ʃ` (*Shri, Bush, Bishkeks*); *NSA-chefen* and *FN-hus* spell the acronym, and the second member has the weaker stress.

## More readings (2026-12-23)

- A Roman numeral after a ruler's name is an ordinal with the article: `Gustav III` den tredje, `Karl XII` den tolfte (sv.wikipedia.org Regentnummer).

## Short u before the stress, compounds (2026-12-23)

| WikiPron, dev | words | before | new fold, old rules | after |
|---|---|---|---|---|
| two thirds | 2,694 | 84.2% | 85.4% | 86.0% |
| the other third | 1,349 | 82.4% | 83.6% | 84.1% |

Both parts are development figures: the counts of the other third, and some of its words, were seen while rules were chosen.

- u before the main stress is short `ɵ`: `kusin` kɵsˈiːn, `musik`, `Europa`. Source: sv.wikipedia.org "Svenska" (unstressed syllables are short). Other vowels were tested and did not gain.
- -ska -sig -mig are endings, not the words ska, sig, mig, so `akademiska`, `flummig` are no compounds; -ta is a second part only after a particle (`återta`). This is a regularity of the list, without a source.
- The e-form of an adjective in -nsk keeps `sk`: `amerikanske` amɛrɪkˈɑːnskə, `spanske` (added 2026-12-24, not measured).

`tools/collapse_sv.py` removes tone accents written on one code point too, and gives a retroflex cluster one r. This is notation.

Left: vowel length in names and loans, wrong about equally often in both directions.

## 2026-12-23: faults of the text pass

`21:a` is an ordinal; `1 249,90 kr` with the öre apart. `den 1/2 liter` is a half, `den 3/4` a date. `kl` without its point is klockan before a number; `1/4 liter` is a fjärdedels liter, `1/4 svarade` en fjärdedel.

## 2026-12-25: frequent words

- The sj sound before a vowel is `sx`, as in the other words (`chef`, `station`, `energi`). `general`, `generation`, `naturligtvis`.

## 2027-01-01: words, short forms and loans

- *-era* verbs keep their stress; endings make no false compounds; frequent words checked against the NST lexicon (CC0).
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).
- Six words rest on Wiktionary alone.

WikiPron, development words (4,043; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 87.2% | 98.6% |
| now | 87.8% | 98.8% |

## A model for the words the lexicon does not have (2027-01-01)

A word of no list is read by `sv.g2p` (in the wheel, 1 MB), the same small transformer as the Danish one ([da.md](da.md#a-model-for-the-words-the-lexicon-does-not-have-2027-01-01)):
0.9 million weights of 8 bits, trained by `tools/train_lex_g2p.py` on the words of the NST lexicon and on 400,000 made-up words that a larger model, trained on the same list, had read.

**Strict split.** A twelfth of the word families is held out: no test word shares a stem or a compound member with a training word, nor its first 70% of letters. The recipe was chosen on
3,000 such words; another 7,000, which no model had read before, were scored once, with the recipe that ships. Both columns have the lexicon without the held-out families. The file in
the wheel is trained by the same recipe on all words. `tools/strict_split.py` makes the split and the scores. (Nine training words of 686,788 still had readings that
`tools/lex_fix.tsv` corrects.)

| 7,000 words, every mark compared | before | model |
|---|---|---|
| right | 43.1% | **77.3%** |
| main stress in the right place | 78.6% | **90.1%** |
| right without stress marks | 50.6% | **79.8%** |
| wrong sounds (PER) | 13.2% | **4.4%** |

**Speed.** 59,000 sentences of Tatoeba per second on one core where it was 126,000. espeak-ng reads 98,000 (its C library) or 58,000 (through Python). `sv-read.lex` holds the model's own
readings of 200,000 frequent words; without it the speed is 39,000. The [table](da.md#a-model-for-the-words-the-lexicon-does-not-have-2027-01-01) has both languages.

**Order of the steps.** Word table, NST lexicon, a listed name + *-s* (*Europas*), short forms and words without a vowel by their letters, the model, and only for what the model does
not answer the older steps: listed word + ending, split into listed words, letter rules. In Danish a listed word + *-s* stays before the model; in Swedish the model was better for
every ending, that one included. An answer counts only if it has as many vowels as the spelling allows. Single letters never go to the model. Forms and compounds of *internet*, *baseball* and *basketball* come
before it.

**Long compounds.** The model garbles one now and then (*favoritsnabbmatsrestaurang*), so splitting long words into listed parts first was tried on 10,104 held-out words of a random split. It loses
at every length: from 18 letters on the model is right in 97%, the split in 20%. Where the two are far apart the model is right as well, so a disagreement does not show which
words are garbled. In Danish it is the same (from 18 letters 81% against 20%).

**The word list.** The converter dropped some words with *au* and *eu* (*autoritär*, *menopaus*, *aulafönster*) without a message: 3,800 words more, now 807,573.

**Real text.** All changed words of 10,000 Tatoeba sentences were read before and after, by what polyg2p says: 1.0% of the running words change, a fifth of them *detta* alone, now
written with a short consonant as the other words are. Better: *dags*, *enligt*, *ifrån*, *varannan*, *offentligt*, *försenad*, *mormors*. What had got worse is corrected by hand: *hit*,
*förbi*, *annorlunda*, *inuti*, *matsäck* and a few more in `src/sv.rs`, and *Mary*, *Netflix*, *Xbox*, *Wikipedia*, *YouTube* in `data/names.txt`. Left: *karaokebaren*, *kebabpizza*, *favoritsnabbmatsrestaurang*, and some foreign names.

**Licence.** The field "Licence" of https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-22/, the page that offers the lexicon: "CC Zero (public domain)".
