# Dutch (`nl`)

> **Note, 2027-01-01.** The scores on this page from before this date were made with
> a table of verbs in -eren (`data/nl_eren.tsv`) counted on all words, the test words included, so
> they can be too high and none of them is a held-out score. The program still ships
> with tables that know every word; scores on test words now come from a build without them (`tools/held_out_build.py`); see
> [data-files.md](../data-files.md#what-ships-and-what-is-scored).

Rules-only engine (`src/nl.rs`), espeak-ng `nl` notation. Gold: WikiPron `nld_latn_broad.tsv`
(58 539 entries, 45 826 single-word headwords). Both outputs are collapsed with
`tools/collapse_nl.py` (ɦ/h, ʏ/ɵ, ɛi̯/ɛɪ, œy̯/œy, ɑu̯/ʌʊ, ɪː/eː, ɔː/oː before r, ts/s in -tie,
hiatus glides, optional final -n of -en) so only pronunciation differences count.

## Numbers

`POLYG2P_SRC=sources .venv/bin/python tools/eval_acc.py nl` — top 18 342 frequent words that
have a Wiktionary entry, frequency-weighted:

| system | word acc | PER |
|---|---|---|
| polyg2p (rules only) | **99.1 %** | **3.2 %** |
| espeak-ng `nl` | 96.8 % | 5.2 % |
| polyg2p + optional `nl.lex` | 99.9 % | 0.0 % (circular: the lexicon is built from the gold) |

Unweighted, over all 45 826 single-word Wiktionary headwords (names and rare loans included),
the rules agree with Wiktionary on 36 995 = 80.7 % (`tools/nl_build_lex.py` reports this while
building the lexicon).

## What is in the engine

* Letter groups: vowel digraphs/trigraphs (aa ee oo uu ie oe eu ui ij ei ou au aai ooi oei eeuw
  ieuw uw ouw auw eau ai oi), diaeresis letters start a new group (ideeën, geëist, coördinatie),
  `-eum` and `i+eu`/`i+ee` split (museum, serieus, dieet), y/qu as consonants.
* Syllable openness → vowel length: a/e/o/u long before one consonant + vowel (ch, ng, nk, ck, sj,
  tj, x count as two; th/ph/qu as one), loan clusters C+r and b/p/k/f/c+l keep the syllable open
  (zebra, publiek) but t/d+l do not (atlas).
* Schwa: trailing chain of unstressed syllables (-e, -en, -er, -el, -em, -es after a single
  consonant, -end, -erd, -eld, -elt, -ig, -lijk, -eren/-elen/-enen, -elijk, -erij, -ering,
  -enis) with the -el/-es/-ent/-ens/-eld/-elt/-ern/-est contrasts (hotel/tafel, succes/huisjes,
  moment/betekent); medial unstressed e: open → ə unless followed by the final unstressed
  syllable (werkgever, werknemer, medeleven) or by r+i (materiaal); closed er/el/en/em + C → ə
  after a full syllable (Nederland, boekenkast) but ɛ after a reduced one (medewerker) and
  before loan clusters nt/ns/nc/ntr (studenten, concentratie).
* The -eren decision (stud-EREN vs ver-ANDER-en) comes from `data/nl_eren.tsv`, aggregate
  counts of ə vs eː per two letters before -er(en) derived from WikiPron by `tools/nl_eren.py`.
* Morphology: unstressed prefixes be-/ge-/ver-/her-/ont-/er-/inter- with checks that the rest is a
  stem with a full syllable (beter, gevel, verder, geving, gener- are not prefixed; ont+v → ɔntf);
  stressed separable prefixes (aan, uit, op, af, in, om, over, onder, door, voor, mee, toe, weg,
  terug, samen, tegen, achter, binnen, buiten, boven, tussen, bij, mis, on, opper …) with
  onset validation (geldig is not ge+ldig) and nasal assimilation (aan/in/on + g/k → ŋ);
  -heid/-heden split off; -tie compound heads (politiebureau, informatiebron) split off.
* Consonants: ɣ (x word-finally, before/after voiceless, in -gisch), sch → sx / s in -isch(e),
  initial ch → ʃ (k before r/l), tch → tʃ, c → s/k, ti/ci + vowel → ʃ (nationaal, sociaal,
  patiënt), -tie → tsi after a vowel, si after a consonant, -rsie → rzi, intervocalic s → z in
  loans (basis, visie) but not after diphthongs or in -ese/-isch, -age → ʒ (≥3 syllables), gn+e →
  nj, w → ʋ (v in wr-), final h silent, words without vowels are spelled (sms, dvd).
* Voicing: final devoicing, coda devoicing before any consonant that cannot start a syllable with it
  (wereldwijd, gezondheid, advies → ɑtfis), v/z/ɣ → f/s/x after voiceless obstruents (except z
  after x), ɣ/v/z/b stay voiced before d (vreugde, hoofden), geminates reduced, t+d → d
  (totdat), d+j → tj (hondje), af+d → ɑv, mis+d → mɪz.
* Stress `ˈ` directly before the stressed vowel (espeak's placement): first full syllable of the
  stem, suffix stress for -ie (not -lie/-erie/-tie), -tie/-sie (syllable before), -eren/-ering
  when the table says eː, -iteit, -uur, -eel, -eur, -oon, -ist, -isme, -iek, -ier, -aal, -aat,
  -ine, -ijn, -oen, -eau, -ees, -ant, -ent, -erij, -ij, -age, -ië (two syllables before), -é;
  compound tails get `ˌ`.
* A built-in exception table (~1 000 entries, chosen by reading errors on the scored word list, so the score is partly in-sample): reduced function words (de, het, een, er, je …),
  frequent English/French loans (computer, website, team, journalist, route …), numbers, and
  words the rules get wrong (bijzonder, natuurlijk, hersenen, namelijk …).
* `cardinal` (één, eenentwintig, tweeëntwintig, honderddrieëntwintig, tweeduizend vijfhonderd,
  drie miljard), `DECIMAL = komma`, `LETTERS`, `symbol` (% procent, € euro, @ apenstaartje …).
* Optional lexicon: if `POLYG2P_DATA/nl.lex` exists it is memory-mapped lazily (`OnceLock`) and
  consulted before the rules; unknown words are then split into lexicon words with s/en/e linkers
  the way `de.rs` does. Build it with `tools/nl_build_lex.py` + `build_lex` (CC BY-SA, data pack
  only). The engine does not see the `--data` flag of the CLI, only the environment variable.

The exception table was chosen on the same WikiPron list this page scores on, so the word scores are in-sample.

## Error analysis (2 472 of 18 342 words wrong, 702 of which espeak gets right)

Grouped by the most common collapsed-phone substitution (count of words):

| count | ours → gold | examples | cause |
|---|---|---|---|
| 192 | ə → eː | Almere, arresteren, strategie, Gerard | pretonic medial e in loans/names keeps eː; no spelling cue |
| 174 | ɛ → ə | hogeschool, doodgeschoten, satelliet, eraf | linking -e- before sch/st in compounds; ge- inside compounds |
| 160 | ə → ɛ | daadwerkelijk, commercieel, diversiteit | er/el + C in compounds and Latin loans |
| 149 | eː → ə | bevorderen, benadering, Jeroen | -eren table ties and names |
| 107 | f → v | uitvoeren, woordvoerder, hulpverlening | WikiPron keeps v after voiceless in some compounds (tf 199 : tv 102 overall) |
| 92 | aː → ɑ | Canada, abonnement, Arabisch, manieren | short unstressed a in loans (kanaal, papier have aː) |
| 85 | s → z | universiteit, cursus, opzetten | -rs- voicing in loans, z after p |
| 80 | ŋ → n / n → ŋ | overeenkomst, ongeacht, aanpak | nasal assimilation at compound seams is inconsistent in the gold |
| 77 | ɪ → i | villa, illegaal, registratie | tense i in closed syllables of loans |
| ~250 | misc. | magazine, frame, drone, handicap, tournee | English/French spellings not in the exception table |

Also notable: WikiPron itself is inconsistent for several frequent items (gesproken ɔ, strijd
without t, gegeten with x, nieuwe ʋ vs vernieuwen u̯, afdeling v vs huisdeur s), which caps what
rules can reach.

## Known gaps

* No compound splitter without the lexicon: linking -e-/-en- before consonants, ŋ/n at seams and
  secondary stress inside compounds are heuristic (werkgever, boekenkast are right; hogeschool,
  daadwerkelijk are not).
* 2026-12-15, two seam rules (no lexicon, no frequency data): a stressed or unstressed prefix is not
  split off when what follows is only consonants + `-erlijk` (`mee|sterlijk`, `in|nerlijk`, `her|derlijk`)
  or, after a stressed prefix, `-lijk` + an ending (`achter|lijke`); and `n` stays alveolar before `g` after
  `aan`/`in`, as after `on` (`aangeven` `aːnɣ`, `ingaan`; espeak-ng and most gold entries write `nɣ`,
  `ŋ` stays before `k`). All 45 872 gold words: 81.96% -> 82.03%; gold words with `lijk`: 431 -> 438 of 535.
  No permissively licensed Dutch pronunciation lexicon was found to ship instead.
* Loanword layers (English, French, Latin) beyond the exception table are read with Dutch
  letter values (frame → fraːmə, tournee → tʌʊrneː).
* Stress is not evaluated by the gold (WikiPron has none); the suffix list and first-syllable
  default are plausible but untested against data.
* `join` is a no-op: no cross-word assimilation (e.g. "het boek" → hə(d)buk).

## 2026-12-23

*sh* before a consonant and at the ends of a word is `ʃ` (*Bishkek, dashboard, squashbaan*): no Dutch compound puts s and h together there. *NSA-baas* spells the acronym.

## More readings (2026-12-23)

- `20e`, `21e`, `3e`: the short ordinal ending is read for every number, twintigste, eenentwintigste, derde (Nederlandse Taalunie, quoted in nl.wikipedia.org Rangtelwoord: `1e, 2e, 19e, 20e, 69e`). `XXe eeuw` is `20e eeuw`.

## Numerals of rulers and centuries

`Willem II` is de tweede, `Lodewijk XIV` de veertiende; one letter with a period before a capital is an initial (`Karel V. Jansen`) (`src/rulers.rs`). Source:
https://nl.wikipedia.org/wiki/Romeinse_cijfers.

## Compounds, seams, spellings (2026-12-23)

- A compound is cut before a known second member (about 900 everyday stems of `src/nl.rs`, collected while reading the development errors, and their regular forms), else after a known first one: `aard|verschuiving`, `boog|schieten`, `levens|onderhoud`.
  The first part ends in a voiceless sound, the second keeps its vowels and gets the secondary stress. Endings that look like a word are not cut (`vermin|derde`, `war|mere`, `bor|stel`), nor is the end of a loan
  (`fabrikant`, `kapitaal`, `digitaal`, `resistent`) unless a known word stands before it.
- Seams the letters show: after *-heids- -teits- -schaps- -ings-*, before *-achtig*, between two equal consonants after a long vowel (`oog|getuige`); *zeventig* in a number word has `s` (`drieënzeventig`).
- *th* is `t` (`synthese`), *ou* is `u` in French words (`route`, `coup`), *y* is `i` also in a closed syllable before *c t l s ch* (`psychose`), old *ae* is `aː` (`Haelen`),
  *geo-* is not *ge-* + *o*, *-igheid* and *-isch* forms.
- Adjectives of two parts in *-ig -lijk -baar -zaam* have the main stress on the last full syllable before the ending (`afhankelijk`, `voorzichtig`, `veelzijdig`, `waarschijnlijk`), adjectives in *onge- onbe-
  onver- onont-* on the stem (`onbekend`, `ongeveer`); nouns in *on-* (`ongeval`), numerals and *-achtig* keep the first stress,
  as do compounds with a noun in *-heid* (`verkeers|veiligheid`) or an adjective such as *-vriendelijk -afhankelijk* (`klant|vriendelijk`). The stress is one syllable earlier before *-elijk* with a schwa (`oorspronkelijk`, `noodzakelijk`); loans in *in-* have it on the second part (`infectie`, `introductie`). A regularity found on 502 words with a marked stress and confirmed on 240 others (below).
- One-syllable words of the exception table have their stress mark (`zes`, `tien`, `twaalf`, `thuis`, `wraak`); function words have none.
- `tools/collapse_nl.py` folds `v z ɣ` with `f s x` after a voiceless obstruent (Dutch Wikipedia, "Assimilatie (taalkunde)": *afzakken*, *bakzeil*), where the gold writes either and Dutch has no contrast.

Both parts are development figures: the second was not read, but every candidate rule was scored on it too.

| Development words | before | scoring fold only | now |
|---|---|---|---|
| 30,513, errors read | 82.32 % | 83.61 % | 87.28 % |
| 15,359, errors not read | 82.75 % | 84.11 % | 87.46 % |
| all 45,872 | 82.46 % | 83.77 % | 87.34 % |
| frequent words | 99.10 % | 99.14 % | 99.24 % |

The word list has no stress marks. Stress was compared with the marked words of English Wiktionary: 399 random words of three syllables or more 65.7 % to 74.3 % (read) and 59.5 % to 66.4 % (not read); 742 words, most of them in *-ig -lijk -baar on-*,
59 % to 79 % (502 read) and 60 % to 75 % (240 not read) by the stress rule alone.

## Word stress (2026-12-25)

- `data/nl_stress.txt`: loans, adverbs and verbs in *over- onder- voor- om- weer-* whose main stress the endings do not show (`familie` faːmˈili, `natuur`, `controle`, `wanneer`, `waarom`,
  `overtuigen`), written by hand while reading the words where polyg2p and espeak-ng differ; a compound uses it for its parts (`familieleden`). Words with both readings keep the noun (`onderzoek` ˈɔndərzuk, `onderzoeken` ɔndərzˈukən).
- *terug-* is tərˈɵx- (`terugkomen`); it was tˈeːrɵx-. *beter, bezig, bevend, gevend* are no *be-* and *ge-* words. *-ciële* has `ʃ` (`financiële`). Endings `-ect -uct -ict -cratie -iëren -biel -fiel -tiel`.
- 1.7% of the words of running text changed.

## 2027-01-01: words, short forms and loans

- Main stress and hidden vowels of 27,000 words from the word list of the Instituut voor de Nederlandse Taal (CC BY; ipa-dict states no version).
- Inflected forms and the plural in *-s* keep the reading of their word; verbs in *-eren*; voiceless b d g z at compound seams.
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).
- 17 words rest on Wiktionary alone (block in the source).

WikiPron, development words (36,654; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 89.5% | 98.5% |
| now | 90.3% | 98.7% |

## The INT list against Wiktionary (2027-01-01)

`nl-int.lex` keeps the vowels of the rules where the development words of WikiPron back them against the list: a full *e* in learned *re- pre- cre-* (*redactie*, *relevant*), *-erieur*, *atletiek*,
ɛ in *persoon* and *arrest*, a schwa in *ome* and *rape*, ɑ in *planbureau*. *œy* and *ʌʊ* of the list were written with other signs than those of the rules (*tuinbouw*, *zuidwaarts*); *compromissen* has ɪ.
*afdruk* and *afdoen* have v, *aardolie* and *aardappel* d. Against the last release 284 of the 23,839 most frequent words that are not test words are better and 12 worse; the INT backs the 12.
