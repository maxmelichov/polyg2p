# Irish (`ga`, also `gle`)

Rule file `data/rules/ga.rules`, status *indicative*: the gold is a mix of three dialects without labels.

## Variety and notation

The common core of the standard (An Lárchanúint) with the sounds of Connacht: stress on the first syllable, *ao* `iː`,
broad *bh mh* `w`, long vowels before final *ll nn m* (`ceann` `cɑːn̪ˠ`, `trom` `t̪ˠɾˠuːmˠ`), *-igh, -idh* `iː`, the
conditional *-fadh* `əx`. Every consonant is broad (`ˠ`) or slender (`ʲ`, `ʃ c ɟ ç`), read from the vowel letters next to
it; the file writes the slender ones with Cyrillic letters inside. Eclipsis and lenition, the unwritten vowel (*gorm*
`ɡɔɾˠəmˠ`, *dearg*), the diphthongs of *abh amh adh agh*, the devoicing in *fágfaidh* are rules. Words with the stress on the
second syllable (*anois, amach, isteach*) are listed.

Sources: Wikipedia "Irish orthography". Number words after Unicode CLDR.

## Accuracy (2026-12-22), WikiPron `gle_latn_broad`

Test = words with sha256 % 5 = 0, scored once. `lang` folds how the dialects sound the same phoneme
(`tools/collapse_ga.py`: *a* `ɑ a æ`, short *i u o*, *bh* `w vˠ`); endings and vowels that differ by dialect stay errors.

| set | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 7 704 | 56.7% / 14.0% | 68.4% / 10.3% |
| **test** | 1 917 | 54.8% / 15.2% | **66.8% / 11.2%** |

espeak-ng `ga` on the same test words: 1.8% / 66.9%, mostly because it does not write `ˠ`. With its symbols converted, `ˠ`
removed on both sides and `w` = `v`, it reaches 27.1% / 32.3% on dev.

What the remaining errors are: words with a single transcription, from one dialect only (55% of the words). The most
frequent differences are Ulster *-ach* `ax` and short unstressed *á ó*, Connacht *-igh* `ə`, Munster *-igh* `ɪɟ`.

## Known gaps

* One accent only; Munster stress (*cailín* on the last syllable) and Ulster vowels would be files of their own.
* Lenited initial l n (*mo leabhar*) is not told from the unlenited one; compounds written as one word (*cheolchoirm*) lose
  the full vowel of the second part.
* Conditional *-adh* before a pronoun (`ətʲ ʃeː`) needs the next word.

## 2026-12-23

* Eclipsed *f* before a slender vowel: *bhfear* `vʲaɾˠ` (was `vʲhaɾˠ`: the *f* passed for the future ending).
* *aghaidh, haghaidh* `ai` (was `aiiː`); Wiktionary gives Connacht `ˈai(ə)`, Ulster `əi̯`.
* Ordinals in digits, 1 to 20: *7ú* `ʃaxt̪ˠuː` (was the letter *ú* after the cardinal), words from the number list of Wiktionary.
* *ck* in names is one `k`.
* `km/h`, `km/u`: *ciliméadar san uair* (was the letters). Source: speed limit bye-laws of Dún Laoghaire-Rathdown County Council, 2017, in Irish.
