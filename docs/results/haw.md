# Hawaiian (`haw`)

Rules in `data/rules/haw.rules`, the standard of the revitalised language. The spelling with ʻokina and kahakō is phonemic. `'`, `’`
and `` ` `` next to a letter are read as the ʻokina. Letters outside the alphabet are read with the sound they are borrowed with
(`Gaberiela` kapeliela, `Betelehema` pekelehema). Stress: a long last vowel or a last diphthong, else the penult. Numbers are the
modern counting (`iwakāluakūmākahi`, `haneli`, `kaukani`).

Sources: Wikipedia "Hawaiian language", "Hawaiian phonology"; Omniglot, numbers in Hawaiian.

## Scores

There is no collapse file; `lang` equals `broad`.

`tools/eval_rules.py haw`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_haw.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| haw_latn_broad | dev (1734) | polyg2p | 99.4% / 0.1% | 99.4% / 0.1% |
| haw_latn_broad | dev (1734) | espeak | 60.8% / 8.3% | 60.8% / 8.3% |
| haw_latn_broad | test (411) | polyg2p | 99.5% / 0.1% | 99.5% / 0.1% |
| haw_latn_broad | test (411) | espeak | 59.1% / 8.3% | 59.1% / 8.3% |

## Known gaps

* Texts without ʻokina and kahakō lose the glottal stops and the long vowels.
* The number words agree with the converter of the University of Hawaiʻi at Hilo (wehe.hilo.hawaii.edu/numbers.php).
* Stress is not scored (the gold has none); secondary stress and the stress of long compounds are not marked.
* `w` is always written w; many speakers have v between vowels.
