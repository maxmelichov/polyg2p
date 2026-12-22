# Kurtöp (`xkz`)

Rule file `data/rules/xkz.rules`: the Tibetan-script orthography of the Bhutanese government, which is phonemic. High and
low tone after the syllable. Status: indicative.

## Accuracy (WikiPron `xkz_tibt_narrow.tsv`)

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 342 | 0.0% / 75.0% | 99.1% / 0.2% |
| test | 72 | 0.0% / 76.7% | 97.2% / 0.5% |

`broad` folds only notation marks, `lang` also `tools/collapse_xkz.py`. espeak-ng has no voice for the language. The test split was scored once.
The broad row is low because the gold writes the tone as an accent on the first vowel and ɐ, c͡ɕ, ç for a, tɕ, ɕ.
`lang` compares the tone of the first syllable only, because the gold has no other.

## Known gaps

* Only the first syllable of a word has a tone of its own; as the script does not show words, every syllable gets one.
* No numbers.
