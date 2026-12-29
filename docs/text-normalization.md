# Text normalization

Raw text can go straight in.

| Written | Read as |
|---|---|
| `am 3. Oktober` (de) | am dritten Oktober |
| `1939–1945` (de) | the two years with *bis* between them |
| `2 km`, `5 km` (pl) | dwa kilometry, pięć kilometrów |
| `Louis XIV`, `Chapter IV` | the number, not the letters |
| `z. B.`, `e.g.`, `av. J.-C.` | the words they stand for |
| `www.example.com` | double-u double-u double-u dot example dot com |
| `50 €/kg`, `±5`, `v2.10.3` | the signs in words, in 273 languages |
| `Aku bilang, I don't know what you mean.` | the English as English, in the sounds of Indonesian |
| `[laughs]`, `[pause 0.5]`, `[my_tag]` | passed through unchanged |
| `замо́к` (ru, uk, be, bg, sr, mk) | the stress mark is obeyed |
| `мoлоко` with a Latin o; in a language with Latin letters also `cаt` with a Cyrillic а | the word it looks like |
| `&amp;`, `<br>` | HTML is decoded, tags are left out |

## In detail

- **Numbers** in most languages (233 rule files have no number words of their own and most of these read digits in another language; [the page of the language](languages.md) says so): cardinals, decimals, thousands separators (also written with spaces, `200 000`), a minus sign before a digit (about 50 languages), percent, and the currency signs `$ € £` with or without a space (`₹` in the Indic languages; `¥` only in some; `R$`, `Rp`). Nine digits written `600 123 456` are read as a phone number, group by group. A number past a
  language's largest scale word is read digit by digit. Native digits (`५`, `৫`, ...) are converted for the Indic
  languages only. zu, xh, rw, sn and om read 0 to 999,999,999 from hand-written grammar tables; their results pages
  list the uncertain forms.
- **Signs, scales, scores, short dates, versions, telephone numbers, file names, web addresses and codes** in the languages with a table in
  `data/signs/` (273): `≥ 18`, `±5`, `1:25 000`, `5–10`, `50 €/kg`, `v2.10.3`, `+39 333 1234567`, `A4`. A date, a score or a time is read as one only
  where the text shows it (`am 15/3`, `won 3:2`); otherwise the two numbers are said (`Müllerstraße 15/3`). Which sign groups thousands is
  in [docs/number-separators.md](number-separators.md).
- **Years, decades, times and dates** in English, German, Spanish, Italian,
  Portuguese and French: `1990s` → nineteen nineties, `14:30 Uhr`,
  `12/03/2021`, `2021-03-12`, `am 3. Oktober` → am dritten Oktober. Danish,
  Swedish and Dutch count the hundreds of 1100 to 1999 (`1959` → nitten hundrede
  og nioghalvtreds, nitton hundra femtionio, negentien honderd negenenvijftig). A span of
  years (`1939–1945`) is read with the word for "to" in English, German, Danish,
  Swedish, Dutch, French, Spanish, Portuguese, Polish, Czech, Slovak, Slovene,
  Estonian, Indonesian and Vietnamese (`1939 bis 1945`). Numeric
  dates (`12.3.2021`) and clock times are also read in Dutch, Swedish, Danish,
  Polish, Czech, Romanian, Turkish, Finnish, Indonesian, Russian, Ukrainian
  and Greek; clock times also in Hungarian. These rules look at the words around the number and leave the text
  alone when the context is unclear.
- **Units** after a number in 51 languages (`src/units/`, plus Finnish in its
  own reader): `5 km`, `20°C`, `3 m²`, `5 m2`, `16 GB`, `100 km/h`, with the
  form the number asks for (pl `2 kilometry`, `5 kilometrów`; sl dual;
  lv, ro, et rules) and, in Swahili, Hausa and Oromo, the unit before the
  number. A range in front of a unit takes the language's word (`5–10 km` →
  fünf bis zehn Kilometer; ko `5~10 km`), and `2×3`, `5x10 cm` are read as a
  product. `1` takes the word the unit's gender asks for in German, French,
  Spanish, Italian and Portuguese (`1 h` → eine Stunde, une heure). One-letter
  symbols are listed only where the letter is not a common word of the
  language, and are refused before an apostrophe or a hyphenated clitic
  (it `2021 l'Italia`, ro `2020 s-a născut`); a few short symbols can still
  coincide with a word (sv `min`). Languages whose numbers must agree with the noun class (zu, xh,
  rw, sn), si and tl have no unit table yet.
- **Ordinals written with digits**: de `3.`, es `1.º`, it `1°`, sv `3:e`,
  ru/uk `1990-х`, `3-го`, `2-га`.
- **Roman numerals** where the text shows they are numbers (en de fr es pt it
  ru pl): `siglo XX`, `XXe siècle`, `w XVI wieku`, `в XX веке`, `Henry VIII`,
  `Louis XIV`, `Chapter IV`, `Section V`. A numeral needs a context word:
  a century or heading word, or a regnal name. A single `I` is the English
  pronoun far more often, so it is read only at the end of a clause
  (`Part I.`), after a capitalized heading word inside a sentence
  (`World War I began`, `Phase I trial`) or between a regnal name and `of`
  (`Henry I of England`); `After the war I went home` and
  `I told Mary I would come` keep the pronoun, and initials
  (`John V. Smith`) stay letters. A numeral this rule does not recognise
  (`Henry I was king`) is left as written.
- **Abbreviations** written with a period: `Dr.`, `z.B.`, `z. B.`, `bzw.`,
  `e.g.`, `p.m.`, `Sr.`, `dott.`, `sig.ra`, `Mme`, `av. J.-C.`; tables also
  for Dutch, Turkish, Danish, Swedish, Russian, Polish, Czech, Slovak, Slovene,
  Latvian, Finnish, Hungarian, Romanian, Ukrainian, Indonesian and Greek. Eras
  are read with or without a space (`f.Kr.`, `f. Kr.`, `př. n. l.`, `до н. е.`).
  A few abbreviations written without a period are read too: Danish `fx`,
  Estonian `nt`, `jne`, `eKr`, Czech and Slovak `cca`, and Vietnamese titles and
  institution names (`TS.`, `TP`, `UBND`). Capital initials before a name
  (`D. H. Lawrence`) stay letters.
- **Letters, acronyms and web addresses**: `la h y la ñ`, `FBI`, `l'ADN`,
  `КГБ`, `ΔΝΤ` → Διεθνές Νομισματικό Ταμείο,
  `www.example.com` → double-u double-u double-u dot example dot com.
- **English inside another language** of the Latin script (not those read by a rule file): two or more English words side by side
  are read as English (`by the way`), in Malay and Indonesian a single one too (`phone`, `partnernya`), in the sounds that
  the speakers of the language say it with: Malay `fˈon`, `wˈet`, German `baɪ də vˈeː`. `data/english_words.txt` tells what is
  English: it marks the words that the language has too (Malay `main`, `air`, `jam` stay Malay), and one of the two words must
  be one that the language cannot have (German `Der Idiot war intelligent` stays German). French, Norwegian, Luxembourgish and the
  languages without marks (Swahili, Tagalog) read only a passage of three words or more as English. Common words
  and names such as `podcast`, `online`, `E-Mail`, `Spotify` are read as speakers say them
  (`data/names.txt`, and `data/english_loans.txt` for seven languages of central and eastern Europe; the names of people and places in it for eight more), also with an ending (`podcastu`).
- **Tags** in square brackets pass through unchanged: sounds and actions
  (`[laughs]`, `[clears throat]`), a few moods (`[excited]`), speakers and
  pauses (`[S1]`, `[speaker 2]`, `[pause 0.5]`) and any word with an underscore
  (`[my_tag]`). Other words in brackets are read: `[the king]`, `[Smith 2020]`.
  The mark of a note after a word is left out: `grew[1]`, `[a]`, `[nb 2]`.
- **HTML** in every text and every language: character references are read as
  their characters (`&amp;`, `&lt;`, `&#39;`, `&nbsp;`), once, so `&amp;lt;` is
  `&lt;`. Tags are left out, a block tag or `<br>` is a pause. An empty line is
  a pause too, a single line break a space. `<tr>`, `<th>`, `<li>`, `<br>` and
  `<hr>` are HTML too, unless each is closed and nothing else in the text is
  HTML: in Python `<tr>Merhaba</tr>` is then Turkish.
