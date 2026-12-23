# Italian (`it`): stress and e/o quality against an independent lexicon (2026-11-28)

PhonItalia 1.10 (non-commercial, evaluation only, nothing from it is in the repo) scores 5,000 sampled forms (dev and test
halves cut by md5 parity, test scored once). Italian stress is counted with the glide of -zione/-ia/-io read as notation
(an unstressed i or u directly before the stress mark is the glide j or w), so `tsiˈone` and `tsːjˈone` have the same nucleus count.

Changes:
- Polysyllabic articles and articulated prepositions (della, alla, una, sulla ...) carry the ordinary primary mark, as
  Wiktionary writes them (/ˈdal.la/, /ˈu.na/); only the monosyllabic clitics in `UNSTRESSED` stay bare. They had `ˌ`.
- `tools/it_kaikki.py` builds `it.lex` from the stress-marked IPA of single-word headwords in the kaikki.org extract of
  en.wiktionary, merged over the WikiPron entries (the first transcription listed decides; the alternatives `last`,
  `closed` and `unanimous` scored lower on dev). It settles stress, open/closed e and o and the voicing of z for 85k words.

| test half (n = 2,496 words, 2,411 with stress) | before | after | paired 95 % CI of the gain |
|---|---|---|---|
| stress position, with `it.lex` | 94.2 % | **96.5 %** | +1.5 .. +3.2 |
| word accuracy, with `it.lex` | 95.2 % | 95.9 % | +0.1 .. +1.2 |
| stress position, rules only | 90.8 % | 91.1 % | +0.2 .. +0.6 |
| word accuracy, rules only | 91.8 % | 91.8 % | 0.0 |

What stays wrong is mostly the lexicon's own disagreement with Wiktionary: Wiktionary writes an open vowel for potrebbe,
sarebbe, centri, remi, tutela and lists both qualities for esempio, membro, debba; the lexicon has the closed one. Forms
Wiktionary has no transcription for (conditionals in -ebbe, many derived forms) fall back to the rules.

## Doubled i / u: the glide is the letter before the vowel (2026-12-21)

famiglia has two i and one /i/. `tools/it_stress.py align` had no preference between them and gave the /i/ to the second one, so
`it.lex` stressed famiglia, figlio, servizio, notizia, inizio, alluminio and dunque on the glide (fiʎˈio, servitsˈio, dʊnkˈwe).
A letter without a nucleus is now preferably an i / u directly before a vowel, and an offglide is read as the letter it is written
with (sbraitio /zbrajˈti.o/, aploidia). The PhonItalia score above could not see the error: counting only the nuclei after the
stress, `fiʎˈio` and `fˈiʎo` are equal. Compared on both sides of the stress, over the 81,130 lower-case headwords with a
stress-marked transcription, 657 outputs change: 648 from wrong to right by the automatic comparison; the other nine
(oleificio, tomaificio, reinizio, autoimmondizie, portaimmondizie, raumilio, raumilia, raumiliano, chiunque) were read by hand and
are right too, the comparison counts their other vowels differently. `it.lex` has to be rebuilt with `tools/it_kaikki.py`.

Word table: nessun (was nˈessʊn), ricerche, rimane and rimani (were split as rima + ne, rima + ni), occupo / occupi / occupa / occupano.

## Homographs of the imperative + clitic (2026-12-21)

en.wiktionary lists trovati first as the imperative "find yourself" (ˈtrɔvati) and then as the participle (troˈvati). The builder took
the first entry. An entry glossed as a second-person singular imperative, alone or with a clitic, now decides only when the word has
no other reading (trovati, lasciati, preparati, abituati, stivali, servili). Word table: averla (the verb, not the bird), messe,
ponga, pongo, gregge, greggi, amatori, avevate, desidero.

## Verb endings, elided articles (2026-12-23)

The third person plural in *-sero* (rimˈasero, distrˈussero) and of *-izzare* (organˈizzano), and *estero -a -i -e*, are stressed on the
third syllable from the end (Wikipedia "Italian conjugation": *dissero*, *che amassero* aˈmassero; en.wiktionary *èstero*). `l'80%`,
`dell'11` and `dell'FBI` keep the elided article and join it to the number or the first letter name (`lotːˈanta`, `dellˌɛffebˌiˈi`); in capitals
only before a consonant, *UE* and *IA* (`L'FBI`, `L'UE`), since `L'ALTRO`, `D'UN` are words.

## 2026-12-23

- Ordinals above ten: `il 50º` cinquantesimo, `il 1.000º` millesimo (Unicode CLDR, number spelling); without an article, a counted noun or a name (`un angolo di 90º`) the sign is that of degrees. `l'1,5%`, `l'8,25%`: the article joins the whole number, the decimals follow.
* OMS, ONG are spelled; INPS, CISL, ASL, FIAT, INAIL are words, CGIL `ʧˌiʤˌiˈɛlle`. Source: Olivetti, dizionario-italiano.it (entries OMS, ONG, INPS ...).
