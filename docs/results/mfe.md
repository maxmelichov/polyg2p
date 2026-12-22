# Mauritian Creole (`mfe`)

Status: indicative. Rule file `data/rules/mfe.rules`: the *Lortograf Kreol Morisien* (2011). `ɑ̃ ɛ̃ ɔ̃` for an, en/in, on before a consonant or at the
end, `ʁ` before a vowel (many speakers: ɰ), elsewhere r lengthens the vowel (*zordi* `zoːdˈi`), final stress.

Sources: Akademi Kreol Morisien, *Lortograf Kreol Morisien* and *Gramer Kreol Morisien* (2011); Baker and Kriegel, "Mauritian Creole" (APiCS);
Omniglot (number words). No word list is shipped.

## Score (WikiPron `mfe_latn_broad` + `narrow`; espeak-ng has no voice for it)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 248 | 58.5% / 9.9% | 85.1% / 4.2% |
| test (once, 2026-12-22) | 58 | 62.1% / 10.6% | 82.8% / 6.0% |

`tools/collapse_mfe.py` folds the notation of r, of long a and of the glides.

## Known gaps

* t and d before i are affricated in speech (`ʦi`, `ʣi`); not written.
* Bhojpuri, Hindi and English words keep their own sounds in speech (*rani, parsadi, nonsense*); here they are read as Creole.
