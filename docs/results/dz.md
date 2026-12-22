# Dzongkha (`dz`)

Rule file `data/rules/dz.rules`: the spelling is parsed as in `bo.rules`, with the contracted endings of Dzongkha (བོདཔ,
སེརཔོ, ཉིམ, ཐོཝ) and its own values; registers ˥ and ˩ after the syllable. Status: indicative (small gold).

Numbers: Wikipedia "Dzongkha numerals" and the Wiktionary number module (བཅུ་ཐམ 10, གཅིག་བརྒྱ 100, གཅིག་ཁྲི 10⁴, གཅིག་འབུམ 10⁵); the linking
words of 21 to 99 are those of bo.rules.

## Accuracy (WikiPron `dzo_tibt_broad.tsv`)

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 185 | 31.9% / 22.6% | 66.5% / 10.7% |
| test | 45 | 42.2% / 19.0% | 68.9% / 9.5% |

`broad` folds only notation marks, `lang` also `tools/collapse_dz.py`. espeak-ng has no voice for the language. The test split was scored once.

## Known gaps

* The linking words of 21 to 99 and the order from 10 000 on need a native check.
* A final ŋ or k that is lost in speech is written out, except in དང ཡང ནང; the gold has both.
* The gold sets the register of a second syllable freely; here it follows the spelling.
* The linking words of 21 to 99 and the order from 10 000 on are taken over from Tibetan and need a native check. No
  symbols, no decimal word.
