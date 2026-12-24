# Green Hmong (`hnj`)

Rules in `data/rules/hnj.rules`: starts from `mww.rules` (Romanized Popular Alphabet) and adds the letters of Mong Leng: `dl dlh ndl ndlh`, `aa` ã.

**Score.** Not measured: no word list.

Sources: Wikipedia "Romanized Popular Alphabet" and "Hmong language" (letters marked for Mong Leeg); numerals: Numeralbank copy of Chan, "Green Mong".

## Known gaps

* The sample text for this code (UDHR "blu") is in the spelling used in China (`Nyaob hnob 10, lob 12 hlit`), whose letters have other values. That spelling is
  read by `cqd`, this file does not read it: the text comes out wrong, with b and j reported as unmapped. The two spellings cannot be told apart by a rule.
* Tone sandhi is read where it is written, as in `mww`. Numbers follow the Green Mong list for 7, 20, 100, 200 and 1000 (`xyaa`, `neeg nkaum`, `ib pua`, `ob puas`, `txheeb`); from 300 on, and for zero and the million, the White Hmong words are kept.
