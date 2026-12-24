# Georgian (`ka`)

Rules only (`src/ka.rs`), Mkhedruli (Mtavruli capitals fold onto it). The script is phonemic, so the
module is a letter table plus three allophonic changes and espeak's stress placement. Notation is
espeak-ng's `ka` voice: aspirates `kʰ tʰ pʰ tsʰ` (ქ თ ფ ც), the ejectives written plain (`k t p ts`:
კ ტ პ წ), `q` ყ, `x` ხ, `ɣ` ღ, `tʃ` ჩ, `c` ჭ, `r` რ.

## Accuracy vs Wiktionary (WikiPron `kat_geor_narrow.tsv`)

`tools/eval_acc.py ka --words` on every all-Georgian headword of the gold (20 856, uniform), with
`tools/collapse_ka.py`. `wordfreq` has no Georgian list, so there is no frequency-weighted row.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| all Georgian-script gold headwords (20 856, uniform) | **99.95%** | 0.0% | 86.9% | 1.6% |

This is the agreement of a phonemic orthography with a rule-based Wiktionary module, not a measure
against speakers, and the collapse is generous: it folds the devoiced `ɡ̊ b̥ d̥`, dark `ɫ`, `ɾ`, vowel
diacritics, the ejective mark, and the labialisation: the gold writes a ვ after a consonant as `ʷ`
(`tʰʷ`, `ʃʷ`), so a `v`/`f` right after a consonant is dropped on our side. The ejective/aspirated
contrast of ც/წ, ქ/კ, თ/ტ, ფ/პ and the uvular ყ are all kept.

espeak's 13 points come from the three changes it does not make: the gold devoices word-final `b d ɡ`
(`ადვილად` ...tʰ), reads ვ as `f` before a voiceless obstruent (`ავთანდილ` aftʰandil) and ნ as `ŋ`
before გ ქ კ (`ავანგარდი`). All three are implemented.

## Stress

espeak's pattern, measured on 4 000 headwords: `ˈ` on the first syllable, `ˌ` on every odd syllable
from the third on, never on the last (3 syllables: 1st only, 4: 1st and 3rd, 5: 1st and 3rd, 6: 1st,
3rd, 5th). Georgian stress is weak and its position is not lexical in this model.

## Known gaps

* The ten gold words that disagree are `ბ გ დ` as lone letters (letter names), loans (`ტუალეტი`) and
  consonant clusters the gold writes with an epenthetic vowel (`ლგბტ`, `ჩრდილოეთი`).
* Palatalised/uvular nuances, the labialised consonants before ვ and harmonic clusters are not written.

## Endings and ordinals after digits (2026-12-23)

* A case ending after a hyphen joins the numeral, whose nominative ი drops: `36-მა` ოცდათექვსმეტმა, `40-მა` ორმოცმა, `20-ით` ოცით; რვა and ცხრა lose their
  vowel before a vowel (`8-ის` რვის). Only the last part of the numeral takes the ending.
* `მე-15` and `21-ე` are ordinals (მეთხუთმეტე, ოცდამეერთე), and so is a Roman numeral before საუკუნე or after a name (`ლუი XVI` ლუი მეთექვსმეტე).
* 18 is თვრამეტი (it was read რვამეტი).

Sources: the numerals page of the grammar at peacebridge.ge; Unicode CLDR `common/rbnf/ka.xml`.

## 2026-12-23: postpositions and particles after digits

T. Burchuladze, norms for numerals with postpositions and particles, Institute of Linguistics, Tbilisi (ice.tsu.ge/wp-content/uploads/2020/02/Burchuladze_T_Normebi-2_2019.pdf):
`25-ისათვის` ოცდახუთისათვის, `38-ისკენ`, `9-სავით` ცხრასავით, `2-მაც` ორმაც, `2-ღა` ორიღა, `3-ვემ` სამივემ, `2-ოდე` ორიოდე; the ordinals `25-ეში` ოცდამეხუთეში, `43-ესთან`,
`მე-100-ისათვის` მეასისათვის, `XXV-ში` ოცდამეხუთეში. The ending was read as a word of its own before.

## 2026-12-23: faults of the text pass

ა.შ. მაგ. ე.ი. ე.წ. ბ-ნი ქ-ნი; წ. after a number is წელი; a case ending after a sign joins the noun (`$25-ად` ოცდახუთი დოლარად).
