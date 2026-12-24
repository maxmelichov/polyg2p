# South Azerbaijani (`azb`)

`data/rules/azb.rules` respells the Arabic alphabet used in Iran (Varlıq spelling) in the Latin alphabet of North Azerbaijani, and
`az` reads the result with its numbers and stress. The unwritten ə is put where a consonant would belong to no syllable; ی is i or ı and plain و is
o u ö ü by vowel harmony; the noun ending ‑یت is -iyyət at the end of a word. Persian and Arabic digits are read like 0-9.

**Score.** No list with transcriptions was found: not measured. Development check: 44 of the 49 anthem words Wikipedia prints in both alphabets (seen while
writing the rules); 71% of 7,020 words of Latin-letter Azerbaijani texts, respelled here by the source's letter rules, come back the same.

Sources: Persian Wikipedia "الفبای ترکی آذربایجانی" (confirms the vowel letters, when ə is left out, and ئ before ی in قئید); Wikipedia "Azerbaijani alphabet" (section Arabic script, after Heyat 2001), "Azerbaijani language".

## Known gaps

* Arabic and Persian words whose consonants could stand without the unwritten ə lose it: وطنی vətni for vətəni. -iyyət before a case ending may be read -it
  (جمهوریتی). Final رک is -rək (گرک gərək) except in türk, bərk, tərk, dərk, park: other words in -rk are wrong.
* ی in loans follows the harmony of native words (آمریکا amrıka); plain و for ü ö in a word without front letters is read o (سو su "water" as so). Pronunciation is that of the northern standard: no southern ɢ for ق, no t͡s d͡z of Tabriz. Texts of this language in Latin letters need `az`. Names in Latin letters inside a text are read by `az` as they stand, without the vowels added here.
