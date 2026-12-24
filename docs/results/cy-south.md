# Welsh, southern (`cy-south`, also `cy-sw`)

Rule file `data/rules/cy-south.rules`; it includes `cy.rules` (see `cy.md`) and changes what differs in the south:

* no `ɨ`: *u* and clear *y* are `ɪ iː`, *ae au* `ai`, *oe* `ɔi`, *wy* `ʊi`;
* a stressed vowel in the second-last syllable is long before one *b d g f dd th ch l n r* (*tadau* `tˈaːdai`), short before
  *nn rr s m p t c* and clusters;
* no long diphthongs; `ŋɡ` in *dangos*.

The register is formal: *-au* `ai` (spoken `ɛ`), *oes* `ɔis` (spoken `oːs`).

Sources: Wikipedia "Welsh phonology" (*u* merged with *i*, the half-long vowel of the second-last syllable, short vowel in *gwallt, Pasg*, long in
*llall, pell, heb*: the other way about in the north), Welsh Wikipedia "Cymraeg" (stress). Checked against the dev part of cym_latn_sw_broad.
*gwybod* `ɡwˈiːbɔd` is written out: `cy.rules` reads the short spoken form.
Numbers as in `cy`.

## Accuracy (2026-12-22), WikiPron `cym_latn_sw_broad`

Test = words with sha256 % 5 = 0, scored once.

| set | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 11 885 | 74.8% / 4.8% | 88.6% / 2.2% |
| **test** | 2 842 | 75.3% / 5.0% | **88.0% / 2.5%** |

espeak-ng has one Welsh voice (northern vowels); against the southern gold it gets 25.8% / 21.4% on the same test words.

The test line was scored before the lengths before *ll* and *s* were changed (dev was 88.5%); it was not run again.

## Known gaps

* The vowel before a single *l* is long in *talu, capel*, short in *calon, teledu*; the spelling does not show it and the file
  reads it long. The gold is split too.
* Loans with `z` (*Brasil, bananas*) are read with `s`.
