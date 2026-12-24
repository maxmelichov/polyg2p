# Zhuang (`za`)

Rule file `data/rules/za.rules`: Standard (Wuming) Zhuang in the orthography of 1982. Source: Wikipedia "Standard Zhuang". Tones are
the letters `z j x q h` at the end of the syllable, or `p t k` against `b d g` in stopped syllables; the file finds the syllables
and writes the tone as Chao letters after them (`mwngz` mɯŋ˧˩).

WikiPron `zha_latn_broad`, exact word with tones, split by `sha256(word) % 5`:

| split | words | word acc | PER |
|---|---|---|---|
| dev | 1 343 | 93.7% | 2.5% |
| **test** (one run) | 339 | **90.9%** | 3.4% |

The test split was scored at commit d8bd86b. After it the unsourced number and symbol words were taken out; the word rules did
not change (dev 93.7% before and after). espeak-ng has no Zhuang voice.

## Known gaps

* New loans and names from Chinese (`Gveilinz`, `denva`) have the tone `˧˥` where no letter is written; the file gives `˨˦`. This is
  most of the remaining error and the spelling does not show it.
* Tone sandhi is not made. For Mashan, a neighbour of Wuming, a high tone becomes 33 and a low one 11 only before a sister word of the same phrase and never in `mwngz` (Shen Li and Wei
  Tong, slides of 2022, https://www1.doshisha.ac.jp/~cjtl210/data1/55_shenli.pdf); the spelling does not show the phrase, and no open table for the standard was found.
* `n g`, `n d`, `n y` inside a word can be cut in two ways (`denyingj`).
* Numbers above twelve are read digit by digit: no source for the larger numerals was opened. No word for `%`, `+`, `=` or
  the decimal separator, which are not read.

2026-12-23: 维基百科 壮语 (https://zh.wikipedia.org/zh-cn/壮语, table of loan tones) puts loans from Southwestern Mandarin into the classes 阴平 h, 阳平 z, 上声 j, 去声 without a letter
(the first tone). This agrees with reading the unmarked syllables of loans with the first tone, as here, against the ˧˥ of the word list. No Chinese page on numerals above twelve was found.
