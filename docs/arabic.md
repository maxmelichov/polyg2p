# Arabic and its varieties

Arabic is written without most of its vowels, so polyg2p reads it in two steps:

1. A small character tagger restores the vowel marks (fatha, kasra, damma, sukun, tanwin) and shadda.
   It is the same encoder as the other context models (`src/tagger.rs`).
   Marks the writer already wrote are kept (a few closed-class words read from a table, below, override
   them).
2. Rules (`src/ar.rs`) turn the vowelled text into IPA: the article and sun letters, hamza, the
   long-vowel letters, tāʾ marbūṭa, gemination, stress, and the sound changes of each variety.

The Python package ships a tagger for MSA (`ar-msa.g2p`, 5.1 MB). It vowels the dialect codes too, as far as MSA
vowels fit them, until the optional pack is installed. Without any tagger file the rules still run, but on bare text
they can only read the consonants and long vowels, so the output is poor (10.1% word accuracy on WikiPron Arabic,
27.5% CER on SHAMS dev).

**What needs the optional pack.** The pack (`ar-dialect.g2p` and `ar-lex.tsv`) is not in this repository and not in
the Python package. Paragraphs and examples marked **[pack]** hold only when it is installed. With the package alone the
consonants, the article, the numbers and the closed-class words of a dialect are its own, and its vowels are those of
Modern Standard Arabic, changed by rules.

## Codes

Every code is a node of one variety tree: MSA, or *colloquial* → region → sub-dialect. A generic code (in
italics) stands for its region. The ISO 639-3 codes in brackets are aliases.

| Region | Code | Variety | ق | ث ذ ظ | ض | ج | -a / -e | article |
|---|---|---|---|---|---|---|---|---|
| MSA | `ar` (`arb`) | Modern Standard Arabic (no case endings; see Final vowels) | q | θ ð ðˤ | dˤ | dʒ | a | al- |
| Levant | *`ar-lev`* (`apc`) | Levantine, generic | ʔ | θ ð ðˤ | dˤ | ʒ | e | il- |
| | `ar-lb` | Lebanese | ʔ | s z zˤ; list: t d dˤ | dˤ | ʒ | e | il- |
| | `ar-sy` | Syrian | ʔ | s z zˤ; list: t d dˤ | dˤ | ʒ | e | il- |
| | `ar-jo` (`ajp`) | Jordanian | ʔ | θ ð ðˤ | dˤ | dʒ | a | il- |
| | `ar-ps` | Palestinian, urban | ʔ | θ ð ðˤ (ktīr, aktar, mitl: t) | dˤ | ʒ | e | il- |
| | `ar-ps-rural` | Palestinian, rural | k | θ ð ðˤ | dˤ | dʒ | a | il- |
| Egypt | `ar-eg` (`arz`) | Egyptian (Cairo) | ʔ | list | dˤ | g | a | il- |
| | `ar-said` (`aec`) | Upper Egyptian (Ṣaʿīdi) | g | list | dˤ | dʒ | a | il- |
| Gulf | *`ar-gulf`* (`afb`) | Gulf, generic (Kuwait, Qatar, the Emirates) | g | θ ð ðˤ | ðˤ | dʒ (list: j) | a | il- |
| | `ar-najd` (`ars`) | Najdi | g | θ ð ðˤ | ðˤ | dʒ | a | al- |
| | `ar-hijz` (`acw`) | Hijazi | g | list (hāda, hādi: d) | dˤ | dʒ | a | al- |
| | `ar-bh` (`abv`) | Bahraini | g | θ ð ðˤ | ðˤ | dʒ (list: j) | a | il- |
| | `ar-om` (`acx`) | Omani (Muscat) | q | θ ð ðˤ | ðˤ | g | a | il- |
| | `ar-bdw` (`avl`) | Bedouin | g | θ ð ðˤ | ðˤ | dʒ | a | al- |
| Iraq | *`ar-iq`* (`acm`) | Iraqi (Baghdad) | g | θ ð ðˤ | ðˤ | dʒ | a | il- |
| Yemen | *`ar-ye`* (`ayy`) | Yemeni (Sanaa) | g | θ ð ðˤ | ðˤ | dʒ | a | al- |
| Sudan | *`ar-sd`* (`apd`) | Sudanese (Khartoum) | g | list | dˤ | dʒ | a | al- |
| Maghreb | `ar-ma` (`ary`) | Moroccan | q (list: g) | t d dˤ | dˤ | ʒ | a | l- |
| | `ar-dz` (`arq`) | Algerian (Algiers) | q (list: g) | t d dˤ | dˤ | dʒ | a | l- |
| | `ar-tn` (`aeb`) | Tunisian | q (list: g) | θ ð ðˤ | ðˤ | ʒ | a | l- |
| | `ar-ly` (`ayl`) | Libyan (Tripoli) | g | θ ð ðˤ (list: t d dˤ) | dˤ | ʒ | a | l- |

Where usage is mixed, the MSA consonant is the default and short word lists in `src/ar.rs` override it. Everyday
Jordanian speech has g or ʔ: `ar-jo` reads the ʔ of Amman, `ar-jo-bdw` g. The lists:

- `Q_KEEP`: formal and religious words (qānūn, iqtiṣād, qaḍiyya, ...) keep q in every variety whose ق is ʔ, g
  or k. In Beirut, Damascus, Amman and the Palestinian towns (`ar-lb`, `ar-sy`, `ar-jo`, `ar-ps`) these are the only words
  with q in the default register: an everyday word has ʔ (ʔalb, sūʔ, ʔarīb) whatever the lexicon or the tagger
  heard for it in public speech (`ar-sy-x-formal` reads q everywhere).
- `INHERITED_STOPS` ("list" in the ث ذ ظ column): in Egypt, the Hijaz, Sudan, Damascus and Beirut, inherited
  everyday words (tlāta, tāni, ktīr, dahab, ḍahr, ...) have t d dˤ and every other word s z zˤ (masalan, izā).
  In Damascus and Beirut the written demonstratives keep d (hāda), a few listed words have the sibilant
  (`LEV_SIBILANT`: kizb, zōʔ) and a few more have the stop (`LEV_STOPS`: aktar, mitl). Every form of the verb
  أخذ counts as listed and keeps its d against the tagger (byāxdu); the learned مؤاخذة does not.
  The tagger's reading of a letter can replace the list's (below), with two limits. For the words of the list
  that have one reading only (`INHERITED_FIRM`: the numerals, tūm, tōr, talg, dēl, ḍahr, ...) the list holds;
  the others have a learned twin that the tagger tells by its context (Cairo ثانية tanya "other", sanya "a
  second"; ذهب dahab "gold", zahab "went"). And the tagger may not choose θ ð ðˤ in Cairo, Upper Egypt and
  Khartoum, nor s z zˤ in a variety that keeps θ ð ðˤ outside the
  Levant (Tunis ظل ðˤill): its reading is its region's, and it carried each into the other's everyday words.
- `GULF_J`: the Gulf and Bahraini words with j for ج (diyāy, masyid, yidīd, ...).
- `MAG_G`: the Maghrebi words with g for ق (gāl, guddām, bagra, ...). Tunis, the Sahel and Sfax say qāl (Wikipedia,
  "Tunisian Arabic phonology").
- `K_TSH`: a list for ك → tʃ in Iraq: tʃalb, simatʃ, diːtʃ, as the descriptions of Baghdad have them; the list
  holds against the tagger's reading. The casual register (`K_TSH_CASUAL`) adds tʃaːn, tʃibiːr in Iraq and
  tʃalb, simatʃ, diːtʃ, tʃibiːr, tʃeːf, tʃam in the Gulf (ts in Najd); the default register has k in all of
  those. The local varieties have their own lists (`K_OLD`: Kuwait tʃalb). aku and maːku never have tʃ. There
  is no context rule, and ق → dʒ is not modelled.
- The demonstratives هذا هذه هذي are read hāðā / hāðī with their long ā and the variety's own ذ, and each is
  looked up in the lexicon as written (the entry of the spelling هاذا is not theirs): ð in the peninsula and
  Iraq; in the Levant d or ð; d in the towns of the Hijaz (هادولا, هدول: Arabic Wikipedia, "لهجة حجازية") and in Morocco; z in Egypt and Sudan.

Where the column says e, tāʾ marbūṭa is still -a after emphatics, gutturals and r; outside the Levant it is -a
after every consonant. The colloquial codes also apply: ay → ē before a consonant (bēt), aw → ō in words of
three letters (yōm, mōt; ū in Morocco, Algeria and Tunisia; Wikipedia "Varieties of Arabic", "Levantine Arabic phonology", "Egyptian Arabic phonology"), kasra + يْ /
damma + وْ → ē / ō, no word-initial glottal stop (except ʾinnu), final long vowels shortened in words of more
than one syllable, the ending -iyy of MSA read -i (maṣri, tūnsi; Wikipedia "Egyptian Arabic", "Tunisian Arabic", "Levantine Arabic"), the article vowel dropped after a vowel (fi l-bēt), short fi- before pronouns, and -an on
a list of adverbs (ṭabʿan, masalan, dāyman). The pronoun -h after a long vowel is silent, and that vowel stays long and takes
the stress: معاه maʕā, عليه ʕalē, شافوه šafū "they saw him" beside šāfu "they saw" (Wikibooks "Levantine Arabic/Personal
pronouns"); the Maghreb says the h (mʕāh, ʕlīh). The silent h is described for the Levant, Egypt, Iraq and the Hijaz; the Gulf, Najd, Oman and Yemen follow the
same rule without a source, and may say it. The h of a root is said everywhere, from a list of nouns (intibāh, miyāh, tanbīh). The contractions with the article are read as such: ʕa-l- (ʕala + il-:
عالبيت ʕa-l-bēt, عالسوق ʕa-s-sūʔ) and the demonstrative ha-l- (هالبيت ha-l-bēt), also behind b- l- w- f-
(بهالشكل bi-ha-ʃ-ʃakil), with a short a, the usual assimilation and the stress on the noun; a lam with a vowel
of its own belongs to a word (ʕālam, ʕāli, hālik). The thousands written with a bare alif are numerals, not
the article and a word: الف alf, الفين alfēn, الاف ālāf (MSA: الفين ʔalfayn). MSA reads a short table of words whose final vowel belongs to the word
(huwa, hiya, hāḏā, allaḏī, allatī, ʔallāh).

Vowels by region:

- **Levant**: with the packaged tagger the -a of tāʾ marbūṭa is read -e by rule where the table says e (madrase, ʃarike;
  ɣurfe, but sayyāra, ʃaʒara), and the other short vowels are MSA's (kalime for kilme).
  **[pack]** The tagger vowels the text with the code's own sub-dialect setting. Long vowels before a stressed
  long vowel are read short (ʕalaˈmaːt, maʕluˈmaːt, ħawaˈleːn; SHAMS dev CER 12.20 → 11.80); dictionaries write
  them long (Wiktionary South Levantine dev 12.89 → 13.08).
- **Egypt**: **[pack]** the tagger writes surface vowels (below), and the rules only shorten a long
  vowel in a closed syllable. The packaged file gives caseless MSA-like vowelling and the rules reduce it:
  a short i / u in an open non-initial syllable is dropped, and three consonants in a row take an i. Stress
  goes on a final superheavy syllable, else on a heavy penult; after a light penult it counts the light
  syllables before the last one, back to a heavy syllable or the start of the word: an odd run stresses the
  penult (madˈrasa), an even run the antepenult (ˈkatabit). In Cairo only the stressed vowel stays long
  (kitaˈbiːn; **[pack]** istaˈkuːza); Upper Egypt keeps its own stress rule and its long vowels.
- **Maghreb**: caseless MSA-like vowelling, then a vowel collapse from right to left. A short a / i in an
  open syllable is dropped and in a closed one becomes ə; long vowels, u, a word-initial vowel and the last
  vowel are kept. The old diphthongs are ī ū in Morocco, Algeria and Tunisia (bīt, yūm), before a consonant in words of any
  length (ʃkūn; **[pack]** kūzīna; French Wikipedia, "Arabe tunisien": /aw/ /aj/ > /uː/ /iː/). Morocco has g for ج in gləs, gəzzār, gəns (with the packaged file glas, gins:
  the last vowel is kept)
  (`MOROCCO_G`; Arabic Wikipedia, "لهجة مغربية"), Tunis z next to another z (zūz, zazzār; "لهجة تونسية"). Tunis raises long ā
  to ē (bēb, klēm) unless an emphatic, r, q or ɣ stands next to it or x before it.
- **Gulf, Iraq, Sudan**: **[pack]** the tagger's own setting for the region; then, with either file, the rules. The Gulf, the Hijaz, Najd
  and Iraq break a word-final cluster of rising sonority with a vowel (ħukm → ħukum, ʕagl → ʕagil, ʃahr →
  ʃahar; galb, bint and taħt stay). Hijazi derived verbs written with a bare alif start with a- (**[pack]** atkallam,
  aʃtara, astanna); their verbal nouns keep i- (intigām).
- **First person a-** (the Gulf and the peninsula, Iraq, Jordan, Palestine; the examples are read with the **[pack]**, the packaged
  file often gives another vowel of the stem): the imperfect has a- in the first
  person singular (arūħ, aktib, adri), written with a bare alif that the tagger leaves unmarked or reads with
  the i- of Damascus and Beirut. i- is the helping vowel of a word that begins with two consonants (iktib, ism,
  inkasar, ittifāg), so an alif before one consonant and its vowel is read a- (arūħ, aʃūf, asāfir, aħibb; also
  axu, akīd), except in a short list of function words (iza, ila, ilak, innu, iʃi, ija) and in the verbal nouns
  of the shape idāra, iʃāra, ijāza. Before two consonants the first person is spelled like the imperative
  (اكتب aktib / iktib): a- is read after a negator, "I", or a word for wanting, having to, being able to, going
  to, so that (lāzim aktib, ma adri, biddi aʃtiri), and in the later verbs of the same clause (arīd arūħ
  li-s-sūg aʃtiri); not in the nouns ism, ibn, uxt, a verbal noun, or the perfect of a derived verb (ma
  ʃtaɣal). The commonest comparatives (aktar, akbar, aħsan), awwal and agdar "I can" have a-; āxir "last" is
  read with its long ā when written اخر. Behind w- "and" a bare alif is otherwise a long ā (wāħid, wājib); it
  is the word's own hamza in w-iza, w-innu, in the perfect of ʔakal and ʔaxad (w-akalna, w-axadt) and, where
  the first person has a-, in a hollow verb and "I come" (w-arūħ, w-aʃūf, w-aji).
- **Yemen**: keeps the diphthongs ay / aw (bayt, yawm), as Sanaa and Ḥaḍramawt do. Najd, Oman and the Bedouin
  read ē ō like their neighbours (bēt, yōm, baʕdēn).

Everyday words (pronouns, demonstratives, particles, "I want", the most frequent verbs) come from `data/ar_colloquial.tsv`, whose entries are
tagged with a scope: every dialect, a region, or one code. A word is looked up most specific first:
هو is huwwe in the Levant, huwwa in Egypt and Iraq, huwa in the Gulf and the Maghreb; كانت is kānet in the
Levant but kānit for `ar-jo` and `ar-ps-rural`, whose own entries win over the region's. The table also has
Baghdad's kulliʃ, ʃgadd, xōʃ, hassa, timman, hwāya and āni, the Gulf's abi, abɣa and adri, and ʃlōn with its
pronoun forms in Iraq, the Gulf and the Levant.

Outside the Levant the consonant columns, the word lists and the vowel passes follow the usual
descriptions of each variety's urban or dominant speech. Scores for the varieties that public sets cover are
under Results; all of them are development scores.

Numbers are read as the words of the region (MSA forms for `ar`; the table below), also written with
Arabic-Indic digits (٢٥). `src/ar_text.rs` writes them out before the tagger runs, where it can see what stands
next to a number:

- cardinals up to 10¹⁸ (مليار, تريليون), decimals, minus and percent signs on either side (25%, ٪25);
- MSA: 3-19 agree with the counted noun and hundreds and thousands take the construct form (xamsat ʔajjaːm, xams
  sanawaːt, miʔat riyaːl), numbers after a preposition and years are oblique (fiː ʕiʃriːn dawla);
- MSA ordinals for the hour, the day of a month and the number of a century or a rank (as-saːʕa l-xaːmisa,
  al-qarn al-ħaːdiː wa-l-ʕiʃriːn); the dialects read cardinals there;
- numeric dates (12/5/2024, 2024-05-12; day before month) with the month names of the region, Hijri years, clock
  times, ranges (20-30; not a match result such as فاز 3-1), fractions;
- money ($ € £ ¥ ₪ ₺, ر.س, ج.م, د.إ ..., ISO codes) with its hundredths, and units (كم, كجم, م², °م, كم/س);
- د. and م. before a name, إلخ, ق.م, the signs = + × ÷, phone numbers digit by digit. Web and mail addresses are left.

MSA reads the linking alif: after a word that ends in a vowel the article has no vowel of its own and the
long vowel before it is short (fi l-bajt, ʔila l-madrasa). So do allaːh, allaðiː and the derived verbs and nouns
(huwa llaðiː, ħajθu staxdama). Pronouns, demonstratives and laːkin(na) are read from a table, also behind wa- fa- bi-
li- ka- (wahaːðaː, liðaːlika). Before a pause the tagger's -un / -in, and -an on
tāʾ marbūṭa, are not written (naðˤiːfa, not naðˤiːfatan).

Tāʾ marbūṭa in MSA is t in connected speech and h before a pause (Arabic Wikipedia, "تاء مربوطة"). The h is not written
after a short a (madrasa) and is written after a long one, before a pause or in a word on its own (ħajaːh, but ħajaːt
an-naːs). The packaged tagger does not mark the construct state, so two rules do.

- Nouns (`construct_head`): a word in ة without the article has its t before a word with the article (dʒaːmiʕat al-qaːhira;
  not al-dʒaːmiʕa l-kabiːra, nor before allatiː), and nouns such as madiːna, dʒaːmiʕa, ʃarika have it before a name. Names in ة are
  no heads (makka l-mukarrama, haːla s-saʕiːd: a list, a title such as al-waziːra before them, or a family name in -aːwiː
  after them). In WikiNews, whose case vowels tell construct heads apart, 276 of the 279 words the rule takes are heads, about half of
  all heads; an indefinite second noun (ħaːlat wafaːt) is left without t, since a bare text does not tell it from a verb or an adverb.
- Numerals 3-10 and 100 (`numeral_head`): only before a noun they count that follows at once, by a list and by the shapes of the
  plural (θalaːθat kutub, xamsat ʔajjaːm), not in a year (ʕaːm ʔalfajn waxamsa), before the rest of a number (miʔa wasitta), a
  preposition, a verb or an adjective. Counted on their own: of the numerals spelled as words in WikiNews 27 take the t, all
  rightly, and 9 more should have it; in the classical file of Fadel et al. 138, all rightly, and 27 more. Of the numbers written in digits, the 40
  lines of WikiNews that have one of these (39 numbers) give 17 with the t or in the construct form, none wrongly, and miss 2.

A bare MSA word on its own gives the tagger no context, and it marks each letter by itself, so its marks may belong to two
forms at once (fahm + fahima → *fahma). For such a word the likeliest combinations of its marks are listed and one that makes a
shape (وزن) of the language is preferred (`src/ar_shapes.rs`: about 370 shapes of nouns and verbs, also with the article and the
nisba). Four more preferences have a grammatical reason: the nisba -ijj before "my" -iː, ʔafʕal before the verb ʔafʕala, the
hollow verb with its ending (maːta), and the plural and verbal noun fuʕuːl before faʕuːl. Inside a sentence none of this
is used. A single letter is read by its name (miːm). Names in -يا -يوم -يوس have an i before the ي where three consonants, or a long
vowel and two, would meet (suːrijaː, sˤuːdijuːm; Arabic Wikipedia writes رُوسِيَا, أَلْمَانِيَا and names the rule, "التقاء الساكنين").

The number words of each region (`Count` in `src/ar_text.rs`):

| Region | 2, 11, 13, 300 | Source |
|---|---|---|
| Levant | tnēn, ħdaʕʃ, tlaṭṭaʕʃ, tlātmiyye | Wikibooks, "Levantine Arabic/Numbers" |
| Egypt | itnēn, ħidāʃar, talattāʃar, tultumiyya | Lingualism, "Numbers in Egyptian Arabic"; eu.lisaanmasry.org, "Numbers" |
| Sudan | itnēn, ħidāʃar, talattāʃar, talātmiyya | Chan's Numeralbank, "Sudanese Arabic", for 1 to 40; no source for the hundreds |
| Morocco | ʒūʒ (22 tnīn u ʕəʃrīn), ħḍāʃ, tləṭṭāʃ, təltmya | speakmoroccan.com, "Counting from 11 to 19"; Lingualism, "Numbers in Moroccan Arabic" |
| Algeria | zūdʒ, ħdāʃ, tləṭṭāʃ | Arabic Wikipedia, "لهجة جزائرية" |
| Tunisia | zūz, ħdāʃ (ħdāʃən before a noun), tluṭṭāʃ, tlāθamya | Lingualism, "Numbers in Tunisian Arabic"; French Wikipedia, "Arabe tunisien" |
| Gulf, Najd, Iraq | iθnēn, iħdaʕaʃ, θalattaʕaʃ, θalāθmiyya | playaling.com, "Arabic numbers"; dubaitravel.com, "الأرقام بالنطق الخليجي" |
| Hijaz | itnēn, iħdaʕaʃ, talaṭṭaʕaʃ, tultumiyya | Wikipedia, "Hejazi Arabic" |
| Yemen | iθnayn, ħidʕāʃ, θalāθʕāʃ | Chan's Numeralbank, "Yemen Arabic" (Sanaa) |

### Final vowels

MSA is read without case and mood endings, as speakers do outside formal recitation. With the packaged tagger the
final vowels that belong to the word are kept inside a phrase: those of perfect verbs, particles and pronouns
(ðahaba l-walad, ħajθu, ʔinna); before a pause they go (… ðahab). One word on its own is a citation form (kataba,
kitaːb). The dialect codes drop the MSA final vowels. The file marks this convention with the node `endings` in its
header; the other taggers write pause forms throughout.

### Local varieties

Twenty-four codes name a town, a coast or a community inside one of the varieties above (`ar::ACCENTS`). A local
variety has no tagger node of its own: it is read with the vowels, the rules and the node of its parent, and with
its own consonants. For the letters a local variety names, the parent's lexicon entries and the tagger's
reading of the letter are not used (both are the parent's); the word lists are.

| Code | Parent | Variety | What differs from the parent |
|---|---|---|---|
| `ar-kw` | `ar-gulf` | Kuwaiti | g for ق, dʒ in the old words (`Q_FRONT`: tˤiriːdʒ, sˤidiːdʒ); tʃ in the old k words (`K_OLD`: tʃalb, simatʃ, tʃibiːr); j in the `GULF_J` words; ðˤ for ض |
| `ar-ae` | `ar-gulf` | Emirati | as Kuwaiti, with j for every ج |
| `ar-qa` | `ar-gulf` | Qatari | g for ق, j in the `GULF_J` words |
| `ar-sa-south` | `ar-gulf` | south-western Saudi | g; θ ð ðˤ kept, ðˤ for ض; j in the `GULF_J` words, as the parent (ج is j in towns around Bareq: Wikipedia, "Bareqi Arabic") |
| `ar-om-bdw` | `ar-gulf` | Bedouin Omani (the interior) | g, j for ج, θ ð ðˤ kept |
| `ar-bh-baharna` | `ar-bh` | Baḥārna villages | f for ث, d for ذ, dˤ for ظ ض; dʒ; tʃ in the old k words |
| `ar-hijz-bdw` | `ar-najd` | Bedouin Hijazi | g, θ ð ðˤ kept, ðˤ for ض |
| `ar-bdw-pen` | `ar-najd` | Bedouin of the peninsula | alias |
| `ar-jo-bdw` | `ar-jo` | Bedouin Jordanian | g, tʃ in the old k words, θ ð ðˤ kept, ðˤ for ض |
| `ar-ps-bdw` | `ar-bdw` | Negev Bedouin | g; the article al-, the number words and the month names are the peninsula's, not those of Palestine |
| `ar-iq-mosul` | `ar-iq` | Mosul and the other qeltu towns | q and k kept, ɣ for ر |
| `ar-iq-south` | `ar-iq` | rural southern Iraq | g, dʒ in the old words; tʃ in the old k words; j in the `GULF_J` words |
| `ar-sy-aleppo` | `ar-sy` | Aleppo | dʒ for ج |
| `ar-eg-alex` | `ar-eg` | Alexandria | alias |
| `ar-dz-const` | `ar-dz` | Constantine | q, dʒ, θ ð ðˤ kept, ðˤ for ض |
| `ar-dz-oran` | `ar-dz` | Oran | g, ʒ, t d dˤ |
| `ar-dz-rural` | `ar-dz` | rural Algerian | g, ʒ, θ ð ðˤ kept, ðˤ for ض |
| `ar-ly-benghazi` | `ar-ly` | Benghazi and the east | θ ð ðˤ kept, ðˤ for ض |
| `ar-ma-hilali` | `ar-ma` | Hilali Moroccan | alias |
| `ar-mr` | `ar-ma` | Hassaniya | **vowels wrong**: g, θ ð ðˤ kept, ðˤ for ض are Hassaniya's; the vowels and the number words are Moroccan, while Hassaniya keeps short vowels. Not for use where the vowels matter |
| `ar-tn-sahel`, `ar-tn-sfax` | `ar-tn` | the Sahel, Sfax | alias |
| `ar-ye-hadr` | `ar-ye` | Ḥaḍramawt | g, j for ج |
| `ar-ye-taiz` | `ar-ye` | Taʿizz and the south-west | q, g for ج, t d dˤ; ē ō for ay aw |

The consonants follow the standard descriptions (Holes on the Gulf and Bahrain, Johnstone and Ingham on eastern
and central Arabia, Jastrow on the qeltu dialects, Blanc on Baghdad, Marçais on the Maghreb, Taine-Cheikh on
Hassaniya, Watson on Yemen, the Behnstedt–Woidich atlas). They are the traditional dialect of the place, which
public speech from the same place often is not. `G2p::phonemize_code` and the CLI read these codes (also with
a register subtag: `ar-kw-x-casual`); `Lang::parse` does not know them, and `ar::with_accent` sets one for a
closure. Morphology that belongs to a place (the Gulf's feminine -itʃ, Mosul's -tu) is not modelled.

### Registers

Which consonant a speaker uses is also a matter of register: the same Hijazi speaker says tagnija in everyday
talk and tiqnijja in an interview. A dialect code can carry a register subtag (`ar::Register`):

| Code | Register | ق ث ذ ظ ض ك |
|---|---|---|
| `ar-hijz`, `ar-hijz-x-observed` | observed (default) | educated spoken Arabic: the per-word lexicon, then the tagger's reading of the letter, then the word lists and the variety's default |
| `ar-hijz-x-casual` | casual | the variety's own reflex in every word: a standard reflex (q θ ð ðˤ k) from the lexicon or the tagger is not taken. q stays in a few fixed words (القرآن, القاهرة, قطر, العراق) and, where ق is ʔ or k, in the learned words of `Q_KEEP`. Urban Palestinian and Jordanian ق is ʔ |
| `ar-hijz-x-formal` | formal | the standard consonants q θ ð ðˤ dˤ k in every word |

Vowels, tāʾ marbūṭa and ج do not change with the register, and `ar` has none. `G2p::phonemize_code` and the
CLI read the subtag; `ar::with_register` sets a register for a closure. The observed register is the default
because it is the one that matches connected speech (SHAMS); the casual one matches dictionaries and grammars.

### Latin script (Arabizi)

`ar-eg-Latn`, `ar-Latn-LB`, `ar-lev-Latn` and so on read chat spelling: 2 3 5 6 7 8 9 as letters inside a word, sh kh gh th dh,
el- as the article. Vowel length is read only where it is written double (ktiir, not ktir). No score was made.

## The variety-conditioned tagger **[pack]**

One tagger file, `ar-dialect.g2p`, serves every code. The variety enters each block of the encoder as a
feature-wise modulation computed from the variety's path in a tree: `msa`, or `colloquial` → region →
sub-dialect (`Dialect::path`). A path is a sum, so a sub-dialect is its region plus a residual, and a node the
file does not know is skipped: an unknown sub-dialect reads as its region.

- The Levantine codes read their own path. A region the file lists in its `trained_nodes` header reads its own
  path too; any other region reads a fallback path (`Dialect::tagger_path`).
- Egypt and the generic Levantine code read through an extra node, `gold`, when the file has it. On that path
  the tagger writes surface vowels (every letter marked, sukun and helping vowels written), and the rules read
  the marks as they are, without syncope or epenthesis on top.
- Text is read in windows of at most 180 characters, cut after sentence punctuation when there is any, else at
  a space.
- Marks the writer wrote are kept. A letter with only a shadda still takes its vowel from the tagger.

`ar_diac CODE DATA_DIR` prints the vowelled text; `ar_diac --readings` shows the reading marks too.

### The reading head

Vowel marks cannot say everything the rules need. The tagger has a third head (next to the vowel and shadda
heads) for the letters whose sound depends on the word and the variety, and `diacritize` writes its choice
as an internal mark after the letter (U+06D6 to U+06D9; `normalize` removes these Quranic signs from input
text, so only the tagger can set them):

| Letter | Readings |
|---|---|
| ق ج ك ث ذ ظ ض | the reflex (q / ʔ / g / k, dʒ / ʒ / g / j, k / tʃ / ts, θ / t / s, ð / d / z, ðˤ / dˤ / zˤ, dˤ / ðˤ) |
| ة | silent, or t in the construct state (madrasit il-banāt; -it in Egypt, Jordan and rural Palestine, -et in the rest of the Levant, -at elsewhere) |
| و ي | a plain long vowel (ī ū), or the mid vowel of an old diphthong (ē ō) |

How sure the tagger must be before its reading is taken depends on the letter and the variety
(`reading_tau`): one half for tāʾ marbūṭa and the long-vowel letters everywhere, for ق ج ث ذ ظ in Egypt (ك is
not read there), and for ق ظ in the generic Levantine code; 0.9 for ق ج ك ظ elsewhere; never for ث ذ
elsewhere, where the word lists decide. ض is the variety's own everywhere, by rule: ðˤ where it has merged with ظ (the Gulf,
Najd, Bahrain, Iraq, Yemen, Tunisia, the Bedouin; ar-gulf قاضي qāðˤi, أخضر axðˤar), dˤ elsewhere. For ج the
tagger only says g or j; dʒ against ʒ is the variety's.

Three things are put right in the tagger's marks before the rules read them (`repair_marks`), each a
pattern no word has: a doubled letter with sukūn before a final ي (تسوّْي read tsawwj: the ي is the vowel,
tsawwi); سنة with u and a single n, which is neither sana nor sunna (sana); and a cluster at the start of a
word in Khartoum (tkūn → takūn, kbīr → kabīr, ktāb → kitāb, msāfir → musāfir). One word is read by rule the
same way: ميز in Iraq and the Gulf is the table, mēz. The vowel of an unmarked word-initial alif is set there
too (the first person a-, above).

The construct t needs a head without the article and a noun after it. In the dialects it is not taken on a
word with the article (is-sayyāra xarbāne), on a numeral or a question word written with ة (ثلاثة talāta, شنوة
ʃnuwa), nor before a word that is not a noun: "and" with its word (xarbāne w-lāzim; not walad, waraq), a
preposition alone, with the article or with a pronoun (ʔahwe bidūn sukkar, ʔahwe bi-l-ħalīb, ɣurfe fīha), a
possessive particle (dyāl, btāʕ, tabaʕ, ħagg, mālt), a demonstrative, a pronoun, a question word, a negator, an auxiliary or modal, the imperfect with b- (bi-yrūħ, b-tiħki; not bēt, bēḍ, Pepsi) and a participle of
the tenth form (mistanni).

The lexicon comes first: a letter it decides is not read from the tagger.

## The per-word dialect lexicon (`ar-lex.tsv`) **[pack]**

Which ق, ج, ك, ث, ذ a speaker uses is a property of the word as much as of the dialect: the same Cairene
says ʔalb but qanuːn, the same Syrian tlaːte but saqaːfe. The rules give each variety its default and short
word lists; the optional pack file `ar-lex.tsv` overrides them word by word. One line per (variety node,
written word): `EG<TAB>قلب<TAB>q=ʔ`, kinds `q j k th dh` and `ta` (the vowel of a final tāʾ marbūṭa, `a` or
`e`). Lookup follows the variety's path, most specific node first and field by field, so a sub-dialect line
holds only where it differs from its region; the whole word is tried before its cores (without proclitics
and the article). A word is looked up as it is written: يقرأ (q) and يقرا (g) are two entries, and a word with
a hamza inside it is not looked up without it. Only the hamza at the start, which writers leave out, is
folded: the fields that أكثر leaves open come from اكثر. The other way round, text that leaves a hamza out
(تاخذ) reads the entry of the full spelling (تأخذ) when the file has none for the spelling as written. A letter that occurs twice in a word (ثلاثة, لذيذ) has
one value in the file. MSA never reads the file. Without it nothing changes. Runtime order: lexicon, then the
tagger's reading, then the word lists and the variety's default.

Some values are not read. ض and ظ are not in the file. A reflex a variety does not have is skipped
(`Dialect::never`): Cairo's ʔ and g are not Upper Egypt's, nor the reverse; k for ق is read as g where the
variety has g and not read where it has q or ʔ (it is rural Palestinian only); a stop for ث ذ is not read,
from the file or from the tagger, by a variety that keeps θ ð (Gulf تأخذ and وتأخذ both end in ð), except in
the Levant and Bahrain, where the stop is a local reading (Bahrain الذهب id-dahab).

`ar_reflex CODE [DATA_DIR]` prints the reflexes the rules (and the file) give each input word.

## Files

| File | What it is | Licence | In the wheel |
|---|---|---|---|
| `ar-dialect.g2p` | the tagger: vowel marks, shadda and the reading head, for every code | CC BY-SA 4.0 | no (optional pack) |
| `ar-lex.tsv` | per-word consonant reflexes for the dialects | CC BY-SA 4.0 | no (optional pack) |
| `ar-msa.g2p` | the MSA tagger: vowel marks and shadda, 7 layers, int8; read when `ar-dialect.g2p` is missing | own training, Apache-2.0; sources in `NOTICE` | yes, 5.1 MB |
| `ar-lev.g2p` and the `ar-msa.g2p` without the node `endings` | older taggers | GPLv2 / CC BY-SA chain | no (`tools/bundle_wheel_data.py` refuses the old file) |

Attributions are in `NOTICE`. Without any file the rules still run on the bare text.

### How the packaged tagger was made

`tools/ar_msa_data.py` and `tools/train_ar_msa.py`. The encoder-only model of CATT (Apache-2.0, code and weights)
vowelled 427k sentences: UN records 243k, Global Voices 81k (CC BY 3.0), Common Voice sentences 48k (CC0), Tatoeba
41k (CC BY 2.0) and MASSIVE 13k (CC BY 4.0). Where the 1.8M vowelled word forms of Wikidata's Arabic lexemes (CC0)
list a reading the teacher finds nearly as likely, that reading is taken. Vowelled text (the Van Dyck Bible, public
domain; ClArTTS train, CC BY 4.0) and single words from the same lexemes and sentences are added. Sentences that share
five words in a row with an evaluation text were dropped. No Wikipedia, Tashkeela or Wiktionary text is used directly.
The CATT authors do not say what their model was trained on; its weights are under Apache-2.0. One run, 1.9 hours on a
laptop GPU.

### Four sources to be checked

Parts of the engine rest on four books that were read in a scan whose right to be online is not shown. Each of these parts
is to be checked against a lawful copy. Nothing new is taken from them.

- Cowell 1964, *A Reference Grammar of Syrian Arabic* (Georgetown University Press): the Levantine stems of 59 verbs
  (the first table, see the header of `data/ar_verbs.tsv`); the rows "Damascus" and "Syria" in `data/ar_colloquial.tsv`; in `src/ar.rs`
  the adjectives in -ān, the trades and tools in CaCCāC, the past fahem and ləʕeb, forms V and VI without the a of ta-, the
  participle without the u of mu-, CaCCūC, the short vowel that Beirut and Damascus drop (ktāb), and the adjectives kbīr,
  ždīd, rxīṣ.
- Feghali 2008, *Gulf Arabic: The Dialects of Kuwait, Bahrain, Qatar, UAE, and Oman* (Dunwoody Press): "hundred" and "welcome"
  of the peninsula in `data/ar_colloquial.tsv`; in `src/ar.rs` CiCaC for CiCiC on the Gulf, three verbs of form II (ṣalla, ġaṭṭa,
  waṣṣa), some words in -ān and CaCCāC, and gāʕda (also in al-Qenaie 2011).
- Dickinson 2004, *Spoken Libyan Arabic* (Dunwoody Press): the seven rows "Libya" in `data/ar_colloquial.tsv` (كيف, شنو, مع,
  امس, كسكسي, بكري, يد).
- Abdel-Massih 1974, *Advanced Moroccan Arabic* (Center for Near Eastern and North African Studies, University of Michigan;
  copyright 1973): 14, 17 and 19 of Morocco in `data/ar_colloquial.tsv`; in `src/ar.rs` mya "hundred" (also in the WikiPron
  development words) and no vowel before two consonants at the beginning, stʕml, xtār (also in Wikipedia, "Moroccan Arabic").

### Books without a copy on record

Ten more books head rows in `data/ar_colloquial.tsv`: Holes 1989 and 1990, Hinds and Badawi 1986, Pereira 2010, Singer 1984, Harrell 1966,
Boucherit 2002, Erwin 1963, Watson 1993 and Ingham 1994. `src/ar.rs` also names Harrell 1962 and Johnstone 1967. The rows under these headings name the book that describes the form.
No copy of the book is on record for this project, and the rows have not been compared with it page by page; they may come from memory of the
literature or from secondary descriptions. Treat each as unverified until a page is cited.

### Marks in the verb table

In `data/ar_verbs.tsv`, `*` is a stem with the vowel of formal Arabic (Egypt 12, the Levant 48, the Gulf 55, the Hijaz 57, Iraq 58), and `~` a stem
that no book prints for the dialect, taken from two or more others (Egypt 7, the Levant 8, the Hijaz 23, Iraq 27). The column for Tunisia holds the stems of Egypt.

## Results

Every number here is a development score: each set was used to choose rules or settings, and none is a
held-out test. That includes the sets whose authors call them test sets, and the halves of SHAMS, DialG2P and
Wiktionary that were first set aside as test splits and later scored more than once
(`tests/locked/LOOKS.tsv`). The pack is `ar-dialect.g2p` with `ar-lex.tsv`; text is bare unless a row says
otherwise.

The pack files are not in this repository. The pack rows were measured when it was built and were not run again on 2026-12-22.

| Set (all dev) | Measure | Score |
|---|---|---|
| WikiNews (Darwish et al. 2017), MSA | diacritic error rate without / with case endings | 3.36% / 17.74% |
| Tashkeela benchmark file of Fadel et al. 2019, MSA | diacritic error rate without / with case endings | 4.61% / 19.94% |
| SHAMS dev split, Levantine speech transliterated by hand | neutral CER | 11.85% (Jordanian 12.2, Lebanese 12.9, Palestinian rural 11.8, urban 11.0, Syrian 11.8) |
| SHAMS dev split | consonant reflexes right | 89.9% (the previous pack; not measured again) |
| QCRI DialG2P, Egyptian / Levantine (first half of its eval split) | phone error rate | 3.80% / 5.66% |
| QCRI DialG2P, the same, from the gold vowels | phone error rate | 0.97% / 1.28% |
| Wiktionary Egyptian / Moroccan (half of the headwords) | phone error rate | 11.03% / 15.13% |
| Wiktionary Hijazi / Gulf | phone error rate | 12.30% / 16.01% |
| Wiktionary South / North Levantine | phone error rate | 12.15% / 19.07% |
| Wiktionary Tunisian | phone error rate | 21.16% |

Notes on the sets:

- MSA is read in pause form, so the diacritic error rate with case endings counts every ending as an error;
  the rate without them is the one that describes the output (`tools/ar_der.py`).
- SHAMS (`tools/shams_score.py`, the leaderboard's own scorer) is split by `sha256(seg_id) % 5`; the dev split
  has 278 utterances. Without a tagger file the rules alone score 28.0%. The speakers of this set say q in many
  everyday words where the default register of `ar-ps` now reads ʔ (urban Palestinian 10.4 before that change).
- The scores are read with the English files in the data directory (Latin-script words are read, not spelled).
- DialG2P gives written/spoken pairs with hand-written vowels. Stress, length, e/i and o/u, the initial
  glottal stop, the article vowel and ʒ/dʒ are folded, because its notation cannot encode them. It does not
  write the t of a construct before the article (riħi litrab), which counts against a correct riħit.
- Wiktionary dialect entries (kaikki.org extracts of the English Wiktionary, CC BY-SA 4.0, evaluation only)
  are isolated headwords in citation form, read in the default register; a single word gives the tagger no
  context, and most of the remaining error is of that kind (Limits).

Speed: 26-29 ms per sentence on one core **[pack]**.

### The packaged MSA tagger (2026-12-22)

"Before" is the package without a tagger; "old" is the older, not redistributable `ar-msa.g2p`. DER* and WER* count
only marks that change the reading: no last letter, a sukun is no mark, and the vowel a long letter implies is not
counted. The last three rows are test buckets (`sha256 % 5 == 0`) of sets first used here, scored once.

| Set | n | Measure | before | old | packaged | espeak-ng |
|---|---|---|---|---|---|---|
| WikiPron Arabic, dev | 14 272 | word accuracy | 10.1% | 53.5% | **75.0%** | 42.4% |
| the same, words weighted by frequency | 14 272 | word accuracy | 36.6% | 71.5% | **93.1%** | 73.7% |
| the same, words that are no Wikidata lemma | 3 945 | word accuracy | 17.7% | 57.3% | **61.4%** | 26.6% |
| Arabic Speech Corpus, bare text, dev | 1 531 | phone error rate (its endings count) | 42.1% | 22.7% | 22.1% | not measured |
| Arabic Speech Corpus, vowelled text, dev | 1 531 | phone error rate | 1.56% | - | 1.37% | not measured |
| WikiNews, dev | 400 | DER* / WER* | - | 5.28 / 15.03 | 3.74 / 10.98 | - |
| CATT benchmark, dev | 605 | DER* / WER* | - | 5.91 / 18.03 | 4.58 / 13.71 | - |
| SadeedDiac-25 without its Fadel rows, dev | 483 | DER* / WER* | - | 5.08 / 14.11 | 4.64 / 12.65 | - |
| Tashkeela file of Fadel et al. (classical), dev | 2 500 | DER* / WER* | - | 3.41 / 8.13 | 5.79 / 13.33 | - |
| SHAMS dev, all codes through the MSA file | 278 | neutral CER | 27.5% | - | 18.4% | - |
| CATT benchmark, test | 137 | DER* / WER* | - | 6.26 / 19.97 | 4.63 / 14.11 | - |
| SadeedDiac-25 without its Fadel rows, test | 117 | DER* / WER* | - | 5.29 / 14.97 | 5.22 / 14.34 | - |
| Arabic Speech Corpus, test, bare / vowelled | 382 | phone error rate | 41.4% / 1.38% | - | 21.4% / 1.21% | not measured |

By the plain letter count of `tools/ar_der.py` (without case endings) WikiNews is 3.91% (old 5.54%) and the Fadel file
6.17% (old 3.13%): the old file was trained on Tashkeela text, this one was not.
WikiPron, the Arabic Speech Corpus (CC BY 4.0) dev split and SHAMS dev were read for errors.

Wiktionary dialect headwords read with the packaged file (phone error rate after folding, before → now): Egyptian
28.9 → 16.0, Hijazi 23.8 → 11.3, Gulf 28.7 → 29.5, South Levantine 29.6 → 14.5, North Levantine 25.2 → 21.5, Iraqi
28.0 → 24.7, Moroccan 20.5 → 16.6, Libyan 21.3 → 20.5.

### Single MSA words, construct state (2026-12-23)

The table above was made before these rules. WikiPron Arabic, dev, one word at a time (all / weighted by frequency). A third
of the words, chosen by a hash of the word, was kept aside and first scored when the rules were final:

| Words | n | before | after |
|---|---|---|---|
| read for errors | 9 491 | 75.1% / 93.0% | **77.6% / 94.9%** |
| kept aside | 4 781 | 74.7% / 93.0% | **77.3% / 93.3%** |

Of the words that were wrong before, 150 were compared with the vowelled forms of their Wiktionary pages: about 11% have
our reading as another reading of the same spelling, about 11% differ only in convention (-iː / -ijj, the pausal ending), and
the rest are wrong. So about five of the 25 points cannot be won by any system that sees one word.

Running text (WikiNews, 400 lines) stays as it was: DER* 3.97 → 4.05, WER* 11.64 → 11.64. The names in -يا account for the
loss, since WikiNews writes most of them without a vowel before the ي (102 to 16); without them it is 26 words better.

Tried and not used: a list of readings from the Arabic lexemes of Wikidata for words with one reading. In running text it broke more
words than it corrected (WikiNews 88 against 39, the classical file 48 against 24, counting nouns of four letters and more), and on
single words it misread frequent ones such as هجوم and قوات.

### MSA: WikiPron

All 14,272 WikiPron Arabic headwords (undiacritized, uniform weight), compared after
`tools/collapse_ar.py`. These words were the development set for the MSA choices (the pause form, the
collapse, the article vowel). The rows were scored with the older files:

| Configuration | word accuracy | PER |
|---|---|---|
| polyg2p with `ar-msa.g2p` | **53.1%** | 11.0% |
| polyg2p without a tagger file | 10.1% | 24.7% |
| espeak-ng | 42.4% | 14.9% |

### Dialects: WikiPron, development words

Undiacritized headwords read with the packaged MSA tagger, which knows no dialect. Word accuracy / PER, before and after the change of
2026-12-23 (number words, closed-class words, ī ū in the Maghreb, g in gləs):

| Code | n | before | after |
|---|---|---|---|
| `ar-ma` | 1459 | 38.6% / 16.1% | 39.5% / 15.7% |
| `ar-eg` | 457 | 54.5% / 14.9% | 55.6% / 14.4% |
| `ar-ps` | 2009 | 49.0% / 12.9% | 49.1% / 12.8% |
| `ar-lb` | 338 | 35.2% / 19.0% | 35.5% / 18.9% |

The Gulf, Iraq, the Hijaz, Libya and `ar` did not move. There is no word list here for Algeria and Tunisia.

### Other dialects: arabic-dialects-gold20 (synthetic)

[TigreGotico/arabic-dialects-gold20](https://huggingface.co/datasets/TigreGotico/arabic-dialects-gold20)
(CC BY 4.0, eval only) has 20 sentences per lect with IPA written by a language model from the
dialectology literature; no speaker checked it. Read for 40 rows: the dialect words and the consonants
are right, but about a quarter of the rows have a slip, mostly the MSA article al- / as- where the lect
says il- / l- / əl- (and not consistently within one lect), or stress on the article. So the consonant
column is the more useful one, and a CER difference under a few points means little. CER after folding
notation (stress, ɑ → a, tie bars), and consonant CER (vowels and length removed), 20 sentences each, scored
with an earlier pack (dev):

| Lect (code read) | CER | consonant CER |
|---|---|---|
| Egypt (`ar-eg`) | 10.2 | 4.9 |
| Kuwait (`ar-gulf`) | 11.7 | 4.0 |
| Qatar (`ar-gulf`) | 10.1 | 4.4 |
| UAE (`ar-gulf`) | 12.4 | 6.5 |
| Gulf, group (`ar-gulf`) | 13.8 | 6.7 |
| Bahrain (`ar-bh`) | 12.3 | 6.0 |
| Najd (`ar-najd`) | 9.3 | 5.1 |
| Hijaz (`ar-hijz`) | 8.0 | 4.1 |
| Oman (`ar-om`) | 11.3 | 5.2 |
| Yemen (`ar-ye`) | 4.1 | 1.1 |
| Iraq (`ar-iq`) | 9.5 | 3.3 |
| Sudan (`ar-sd`) | 8.7 | 4.3 |
| Morocco (`ar-ma`) | 15.4 | 5.4 |
| Algeria (`ar-dz`) | 14.5 | 4.7 |
| Tunisia (`ar-tn`) | 17.3 | 3.2 |
| Libya (`ar-ly`) | 16.1 | 6.2 |

The MSA file of the set (`ar`) writes full case endings, which polyg2p does not read, so it is left out.

### Known errors

Tunis ثلاثة is tlāθa, two readings of one letter in one word, which the lexicon file cannot hold; it is read
θlāθa. A word list with no sentence around it can get a verb reading (Khartoum كتبت kutabit after مكتبة;
katabt in a sentence). Cairo ثاني and ذهب keep the tagger's reading, sāni and zahab where it takes them for
the learned word.

## Limits

- Latin-script words in Arabic text are read by the English engine, which needs its own files (`en.lex`,
  `en.g2p`) in the same data directory as the Arabic pack; without them every Latin word is spelled letter by
  letter. A compound name with inner capitals is read part by part when each part is a known word or a run
  of capitals (ChatGPT: chat + G P T).
- The past tense in -t is one spelling for "I did", "you did" and "she did" (عملت ʕmilt / ʕimlet): the tagger
  chooses from the sentence, and after a feminine subject it still often reads the first person. No rule
  corrects it: the third person has another vowel pattern in every region.
- The first person a- is not read where nothing marks the word as a first person: a sentence-initial verb
  that begins with two consonants (احكي is aħki or the imperative iħki), such a verb after w- (واكتب), a verb
  whose first letters are ال (العب), and Egypt, whose tagger writes the vowel itself.
- The construct t before an adverb (ʃanṭa ktīr ħilwe), before a verb without b-, or before a participle outside the tenth form, is the tagger's
  to decide; so is a construct the tagger does not see (madīnit ħalab).

- Lexical variation the spelling does not show (ʿala / ʿa, bass / bas, fi / fī) is a coin flip in the
  gold, and polyg2p takes the more frequent form.
- A loanword that starts like a proclitic plus the article (كالسيوم) is read with the article, since
  the marks cannot tell them apart.
- MSA in running text has no case endings, and no option for them (Final vowels).
- The packaged tagger is weaker on classical text than on modern text (the Fadel row under Results), and it knows no
  dialect: it gives the dialect codes MSA vowels, which cost about 6 points of SHAMS CER against a Levantine tagger.
- Numbers: the gender of a counted noun comes from a list of the plurals that follow numbers most often, and from
  -āt; an unlisted broken plural leaves the number in its free form. Each region has its own number words, but for some
  no source was found: 11 to 19 in Iraq (the Gulf words are said), the hundreds of Algeria (as in Morocco), Sudan and Yemen, and all
  of Libya (the Levantine words). A date with both parts up to 12 is read day first.
- Gulf k → tʃ and ج → j follow the lexicon, the tagger's reading and short word lists; Najdi affrication and the finer Maghrebi vowel loss are
  not modelled.
- A single word is harder than a sentence: a citation form like أبرز can be a perfect (abraz) or an imperative
  (abriz), form II verbs are written like form I (علم ʕallam / ʕilim), and the tagger has no context to choose.
  Most of the remaining error on the Wiktionary sets is of this kind.
- Loanword vowels: و ي in a loanword are often ō ē (balkōn, asˤansˤēr) and the unstressed long-vowel letters
  short; the tagger reads them as in native words.
- Phrase level: the article after a vowel and the MSA linking alif are handled; cross-word epenthesis (bint
  kbīre → binit kbīre) and the Egyptian assimilation of the article to ج ك are not.
- Homographs the context does not settle are read with the commoner vowelling (وكتب as wa-katab or wa-kutub).

## 2026-12-25: frequent words

- A final ى after the article is read as ي (المصرى, الدورى, as Egyptian print writes it) but in the words that do end in -ā (المستشفى, الكبرى). بكره is bukra in the Levant and the Gulf.

## 2026-12-26: names, and nouns on their own

- About 60 names and loans that the MSA tagger missed inside a sentence are read by a table (`NAMES` in `src/ar.rs`), also after one of wa- fa- bi- li- ka- (not after two, nor after لل): فرنسا *faransā* (was
  *faransan*), الأرجنتين *al-arjantīn*, بكين *bikīn*, بوتين *būtīn*, كاميرا *kāmīrā*. A name that carries the writer's own marks is read by those.
- About 120 everyday nouns that the tagger took for a verb, or read with another first vowel, when they were the whole text (`ALONE`): تونس *tūnis* (was *tawnus*), كرة *kura*, ثلاث
  *thalāth*, سبب *sabab*. In a sentence the tagger still decides.
- WikiPron, development words, one word at a time: 77.5% to 78.4%, weighted by frequency 94.3% to 96.0%. The misses on this list showed which words to add.
- Egyptian: a word that ends in -a and not -i keeps it after "and" and the article too (الموسيقى *il-musīqa*, وتعالى *wi-taʕāla*), ايوه is *aywa*, هدى *huda*, and no -it before
  a following اوي or دلوقتي (كتيرة اوي *kitīra awi*).
- The marks ، ؛ ؟ ۔ of an Arabic sentence inside a text of another language are kept as , ; ? . there; they were lost.

## 2026-12-26: the last h, and frequent words

Every dialect code dropped the last h of nouns such as انتباه, مياه and تنبيه, and shortened the vowel before the silent pronoun
of معاه, ابوه and شافوه, so "they saw him" sounded like "they saw". Both are fixed, with and without the optional files. فقط
has q in every variety; شيء is ši in the Levant; ليه is lē in the Levant and the Hijaz; دايما has two syllables; عبدالله
has ʕabdalla; ابو, اخو and their pronoun forms have a- without a hamza too.

Without the optional files a dialect was read with the vowels of MSA, so its commonest words were wrong: هون was hawan, مين mēn, بدك badak.
About 120 of them are now in `data/ar_colloquial.tsv` for the Levant, Egypt, Iraq and the Gulf, and verbs with ي have yi- in the Levant,
Egypt and Iraq (yirūḥ, biyiktub; not yamīn, yahūd). Word accuracy / PER on the WikiPron development words, before and after the changes of this day
(most of the gain is on words of the new table):

| Code | n | before | after |
|---|---|---|---|
| `ar-ps` | 2513 | 42.1% / 14.9% | 42.9% / 14.5% |
| `ar-eg` | 590 | 42.9% / 18.1% | 44.4% / 17.6% |
| `ar-hijz` | 1891 | 54.4% / 11.5% | 54.8% / 11.4% |
| `ar-ma` | 1833 | 37.2% / 16.7% | 37.4% / 16.6% |

Still open without the optional files: a word in -يه of four letters or more (سوريه, خليه) ends in a short -i, the present tense with ت and ن
keeps the ta-, na- of MSA, and the Gulf keeps ya-, which its speakers vary with yi-.
