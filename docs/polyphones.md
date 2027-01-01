# Characters with several readings (`readings`)

Chinese and Japanese characters can have more than one reading. `G2p::readings(text, lang)` (Rust), `Phonemizer.readings(text, lang)` (Python) and `g2p <zh|yue|ja>-readings` (command line, one
sentence per line in, `index:reading` pairs out) choose one by the sentence. `index` counts characters, not bytes. Readings are pinyin with the tone digit for `zh` (`zhong4`, neutral tone `5`, ü
written `v`), Jyutping for `yue`, katakana for `ja`.

This is for programs that do their own word cutting and tone sandhi. `phonemize` for `zh` and `yue` has readings of its own and does not call these models.

A character only ever gets one of its listed readings. Texts longer than the window of 128 characters are read in windows centred on each character. Without the model file `readings` returns an empty list.

| file | where | accuracy, on text that the model was not trained on |
|---|---|---|
| `yue-poly.g2p`, Cantonese | `data/` of the repository | 93.2 % of 3,470 characters with several readings in the HKCanCor corpus; ToJyutping 85.3 % |
| `ja-poly.g2p`, Japanese | `data/` of the repository | 4.9 % errors on 1,290 listed words in Tatoeba sentences, 15.7 % with the dictionary alone; on recitation texts of another style 10.8 % against 16.4 % |
| `zh-poly.g2p`, Mandarin | optional, share-alike | 97.7 % of 9,941 characters with several readings in the g2pM benchmark, 88.0 % with jieba and pypinyin |

**Japanese.** The model reads a text in which the caller has replaced each word with several readings by its code (header field `pu`, word to code) and returns the class `ja:<word>:<reading>`. It knows 855
words and answers for 28 of them, those where it is reliable. The Japanese engine itself looks for a file of another kind, `ja-reader.g2p`; it is not in the repository or the wheel, and without it a word keeps the
reading of the dictionary. With such a file `readings` takes plain text. A `ja-reader.g2p` that does not load is an error that names it.

**Mandarin.** The sentences of the benchmark are from Chinese Wikipedia (CC BY-SA), so the model is treated as share-alike and is not part of the wheel. Its header limits it to 13 characters where it is
better than the dictionary; on 81,768 syllables of read speech that gives 94.3 % against 93.7 %.

The licences of what the models were trained on are in `licenses/NOTICE`.
