# Old Norse (`non`)

Rule file `data/rules/non.rules`. Old West Norse of about 1200 in the normalised spelling of the editions (á é í ó ú ý æ œ
long, ǫ, þ ð). `f` is [v] and `g` [ɣ] inside words, `hl hr hn hv` l̥ r̥ n̥ ʍ, `v` [w], double consonants long, stress on the
first syllable. Sources: Wikipedia "Old Norse" (values, g as [ɣ k ɡ], stress); Store norske
leksikon "norrønt" (accent = long vowel, þ ð); checked against the dev part of non_latn_broad.

Numbers: the Wiktionary number module (1 to 99, þrír tigir 30); hundrað is read as 100, in the sources also 120. þúsund is feminine (tvær, þrjár, fjórar þúsundir);
0 is read ekki "nothing", ours.

## Accuracy

Gold: WikiPron `non_latn_broad`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 209 | 34.0% | 20.3% | 89.5% | 2.4% |
| test (scored once) | 64 | 31.2% | 22.1% | 84.4% | 3.2% |

## Known gaps

* f at the start of the second part of a compound (`búfé`) is read [v].
* -r after a consonant is written as a plain r, not as a syllable; nasal vowels are not written.
* Modern Icelandic values (á [au], æ [ai]) are not used; for those take `is`.
