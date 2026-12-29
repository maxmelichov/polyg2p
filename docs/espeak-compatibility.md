# Compatibility with espeak-ng

Can a voice that was trained on espeak-ng's phonemes read polyg2p's instead? It depends on the language, and for none are the two the same:

- **close**: at most 5 of 100 sounds differ, and every symbol that polyg2p uses is one that espeak-ng uses in this language. Expect small differences: another
  vowel quality, a consonant that is voiced or not. Listen before you switch.
- **known differences**: up to 15 of 100 sounds differ, or polyg2p uses a symbol that such a voice has not learned in this language. Test it, and plan to fine-tune.
- **another transcription**: more than 15 of 100 differ, because polyg2p writes the language in another way than espeak-ng (Russian, Mandarin, Danish).
  Train on polyg2p's phonemes; do not switch an existing voice.

**Stress is not part of the verdict.** Compare the two columns of sentences: where the second is much higher, the sounds agree and the stress marks do not. In Esperanto 4% of the
sentences are the same with stress and 92% without, because polyg2p marks the stress of short words (`mˈi`) that espeak-ng leaves bare (`mi`); Brazilian Portuguese, Romanian and Hungarian are
similar. A voice that learned from such marks will stress those words more.

A difference is not always an error of polyg2p. Often it is where espeak-ng is wrong ([accuracy](benchmarks.md)), but a voice that learned the wrong symbol for a sound
still expects it.

## Before you compare

polyg2p writes the affricates as one symbol, `ʧ ʤ ʦ ʣ`; espeak-ng writes two, `tʃ dʒ ts dz`. A voice trained on raw espeak-ng output needs two:

```python
from polyg2p import Phonemizer, ipa_to_raw_espeak

ipa_to_raw_espeak(Phonemizer()("Charles", "en"))  # 'tʃˈɑːɹlz'
```

Polish `trz` and `drz` are `t̺ʃ` and `d̺ʒ`, apart from `cz` `ʧ` and `dż` `ʤ`; espeak-ng writes `tʃ dʒ` for both, and so does the function.

In Latvian and Belarusian espeak-ng writes a tie, `t͡s`, which the function does not restore.

The output is NFD: `ç` and `ɔ̃` are a letter and a mark. If your voice was trained on NFC, or on phonemes that another program changed on the way, change them in the same way.

## Per language

The first 2,000 sentences of [Tatoeba](https://tatoeba.org) in each language (fewer where there are fewer), espeak-ng 1.52.0 through phonemizer. A sound is a letter with its marks and its length; stress
does not count in the first number. "Same sentence" means that every symbol, stress and word border is the same. Punctuation is left out, the ligatures are taken apart, and both sides are
NFD. These are the oldest sentences of Tatoeba, short and with few names and numbers: other text will differ more. The last column has the symbols that polyg2p writes and that did not occur in espeak-ng's output for 10,000 sentences.

<!-- table -->

| Language | Code | Sounds that differ, % | Same sentence, % | Same without stress, % | Verdict | Most common (espeak-ng → polyg2p) | Symbols espeak-ng does not write |
|---|---|---|---|---|---|---|---|
| Esperanto | `eo` | 0.1 | 4.0 | 91.5 | close | i → j, ∅ → s, ∅ → l, ʃ → h, ∅ → o |  |
| Swahili | `sw` | 0.5 | 32.8 | 87.2 | close | m̩ → m, l → ∅, n̩ → n, u → w, j → i |  |
| Spanish | `es` | 0.9 | 78.8 | 82.7 | close | m → n, ð → d, r → ɾ, x → ʝ, ɛ → e |  |
| Spanish (Latin America) | `es-419` | 1.5 | 71.0 | 74.6 | close | j → ∅, j → ʝ, m → n, ð → d, r → ɾ |  |
| Polish | `pl` | 1.9 | 41.1 | 67.7 | close | ʑ → z, w → v, ɔː → ɔ, d → t, ʑ → ɕ |  |
| Georgian | `ka` | 1.9 | 68.0 | 69.8 | known differences | v → f, d → tʰ, b → pʰ, n → ŋ, ɡ → kʰ | f ŋ |
| German | `de` | 2.1 | 39.8 | 58.1 | close | ɑː → a, ɛ → eː, a → ɑː, r → ɾ, ɑ → ɑː |  |
| Latin | `la` | 2.1 | 33.0 | 67.2 | close | a → aː, ɔ → oː, ɛ → eː, ɪ → iː, ɾ → r |  |
| Hungarian | `hu` | 2.1 | 11.1 | 48.0 | close | ɡ → k, ɟ → c, ɟ → ɟː, z → s, ɟ → cː |  |
| Czech | `cs` | 2.4 | 37.5 | 52.0 | known differences | r̝̊ → r̝̥, k → ɡ, v → f, ʒ → ʃ, s → z | ◌̥ |
| French | `fr` | 2.5 | 33.7 | 54.6 | close | z → ∅, o → ɔ, t → ∅, ɛ → e, ø → œ |  |
| English (US) | `en` | 2.7 | 40.3 | 56.4 | close | ɪ → i, ɔ → ɔː, ɐ → æ, ɾ → t, ᵻ → ɪ |  |
| Greek | `el` | 2.9 | 36.8 | 65.2 | known differences | ∅ → n, k → c, i → ç, s → z, i → j | ɟ |
| Portuguese (Brazil) | `pt` | 3.0 | 5.8 | 42.6 | close | j → y, w → ʊ, ɾ → r, u → ũ, i → y |  |
| Indonesian | `id` | 3.1 | 36.5 | 37.7 | known differences | ɛ → ə, k → ʔ, ə → ɛ, i → ∅, o → ɔ | ʔ |
| Turkish | `tr` | 3.2 | 15.8 | 55.9 | known differences | ø → ʏ, a → aː, i → ɪ, ɫ → l, ɡ → ɟ | ʏ |
| Romanian | `ro` | 3.5 | 9.5 | 37.0 | close | j → i, sʲʲ → sʲ, r → ɾ, w → u, i → j |  |
| Armenian | `hy` | 3.5 | 36.6 | 60.4 | close | ∅ → ə, d → tʰ, ə → ∅, d → t, ɹ → r |  |
| Dutch | `nl` | 3.9 | 17.4 | 42.7 | close | h → ∅, ɪː → eː, ɔː → oː, ∅ → d, d → t |  |
| Italian | `it` | 4.0 | 20.2 | 36.4 | close | e → ɛ, ʊ → u, o → ɔ, ɛ → e, ɾ → r |  |
| Catalan | `ca` | 4.8 | 29.9 | 30.1 | close | ə → ∅, j → i, w → u, ɾ → r, s → ∅ |  |
| Malay | `ms` | 5.1 | 17.5 | 23.6 | known differences | o → u, e → i, ə → a, ɾ → ∅, e → ɛ |  |
| English (UK) | `en-gb` | 6.1 | 17.1 | 23.3 | known differences | a → æ, ɐ → ə, ɒ → ə, i → ɪ, ɪ → i | æ |
| Hindi | `hi` | 6.4 | 4.1 | 23.5 | known differences | ə → ʌ, ẽː → ẽ, ə → ∅, r → ɽ, kː → k | ɽ |
| Finnish | `fi` | 6.7 | 33.6 | 39.4 | known differences | l → lː, l → ∅, s → sː, s → ∅, n → nː |  |
| Western Armenian | `hyw` | 7.7 | 47.8 | 56.5 | known differences | n → ∅, ə → ∅, eː → e, iː → ∅, m → ∅ | ʏ |
| Bulgarian | `bg` | 7.8 | 5.5 | 12.8 | known differences | iː → i, a → ɐ, ɐ → a, l → lʲ, ɐ → ə | ŋ |
| Slovak | `sk` | 8.0 | 14.2 | 21.7 | known differences | tʲ → c, i → ɪ̯, dʲ → ɟ, l → ʎ, u → u̯ | c ɟ ◌̯ |
| Azerbaijani | `az` | 8.1 | 4.5 | 24.1 | known differences | r → ɾ, ∅ → a, aː → ɣ, b → p, c → k | ŋ |
| Ukrainian | `uk` | 8.2 | 3.5 | 21.4 | known differences | s → sʲ, f → β, s → ∅, j → sʲ, d → dʲ |  |
| Kazakh | `kk` | 8.2 | 4.0 | 30.3 | known differences | ə → ∅, j → i, a → ∅, ∅ → u, ∅ → j | ʲ |
| Swedish | `sv` | 8.8 | 10.2 | 19.4 | known differences | ʉ → ʉː, t → ∅, ɛ → ə, iː → ɪ, ə → ɛ | ɖ ɳ ʈ |
| Portuguese (Portugal) | `pt-pt` | 10.1 | 0.9 | 7.0 | known differences | ɹ → ɾ, ə → ∅, e → ɨ, w → ʊ, u → o |  |
| Vietnamese | `vi` | 10.5 | 5.3 | 5.3 | known differences | ∅ → 1, ∅ → 7, ∅ → aː, ∅ → i, ə → 1 |  |
| Afrikaans | `af` | 11.0 | 6.2 | 17.4 | known differences | ɪ → i, ɛ → ə, ʊ → u, ə → œ, ø → œ |  |
| Persian | `fa` | 11.8 | 0.3 | 6.2 | known differences | eː → e, ∅ → e, uː → u, 1 → ɢ, q → ∅ | ŋ ɢ |
| Latvian | `lv` | 13.3 | 5.0 | 7.5 | known differences | ʋ → v, e → ɛ, t͡s → s, e → æ, ∅ → t | v w x ɛ |
| Bengali | `bn` | 13.9 | 2.3 | 8.8 | known differences | ɔ → ∅, ɔ → o, i → j, ʒ → ɟ, ∅ → o | ɽ |
| Korean | `ko` | 15.2 | 1.3 | 1.9 | another transcription | q → ɡ, ɡ → k, t → t͈, s → s͈, d → t | ◌͈ |
| Telugu | `te` | 15.3 | 2.8 | 5.3 | another transcription | r → ɾ, n → m, n → nː, n → ∅, n → ɳ | ŋ ɲ ɾ ʃ |
| Luxembourgish | `lb` | 16.7 | 0.8 | 8.5 | another transcription | ʁ → ɐ̯, e → ə, g → ɡ, ʁ → ɐ, ɳ → ŋ | ŋ ɔ ɡ ◌̯ χ |
| Amharic | `am` | 16.9 | 0.0 | 7.0 | another transcription | ɨ → ∅, ʔ → ∅, β → b, t → tʼ, l → lː | æ ɚ ʷ ʼ |
| English (Scotland) | `en-sc` | 18.0 | 2.0 | 2.4 | another transcription | r → ɹ, ʉ → u, ɒ → ɔ, ʉː → u, ɜ → ɚ | u ɚ ʊ ᵻ |
| Albanian | `sq` | 18.1 | 2.5 | 3.9 | another transcription | r → ɾ, ə → ʌ, ɑ → a, e → ɛ, ɫ → l | ɾ |
| Belarusian | `be` | 18.1 | 0.7 | 7.2 | another transcription | ɔ → o, ∅ → t, t͡sʲ → sʲ, ʈ͡ʂ → ʂ, l → ɫ | o ɫ |
| Macedonian | `mk` | 18.3 | 0.6 | 1.8 | another transcription | æ → a, ɪ → i, l → ɫ, ʊ → u, ɕ → ʃ | c ŋ ɟ ɫ |
| Sinhala | `si` | 18.3 | 9.3 | 13.3 | another transcription | w → ʋ, ə → ɐ, ɹ → r, n → nː, m → ŋ | ʋ |
| Kannada | `kn` | 18.4 | 5.8 | 9.6 | another transcription | ɹ → ɾ, v → ʋ, n → nː, n → ∅, t → tː | ɾ ʋ |
| Serbian | `sr` | 19.0 | 0.6 | 1.1 | another transcription | ɐ → a, ɪ → i, ʊ → u, e → ɛ, ɑ → a |  |
| Slovenian | `sl` | 21.4 | 0.0 | 0.0 | another transcription | aː → a, iː → i, eː → ɛ, oː → ɔ, w → u̯ | ◌̯ |
| Estonian | `et` | 22.7 | 1.2 | 1.6 | another transcription | a → ɑ, ɛ → e, ɵ → ɤ, ɪ → i, ʊ → u | ɤ ʲ |
| Bosnian | `bs` | 23.0 | 0.8 | 1.8 | another transcription | ɪ → i, æ → a, e → ɛ, ʊ → u, ɾ → r |  |
| Croatian | `hr` | 23.1 | 0.3 | 0.9 | another transcription | ɪ → i, æ → a, e → ɛ, ʊ → u, ɾ → r |  |
| Vietnamese (centre) | `vi-vn-x-central` | 24.5 | 0.4 | 0.4 | another transcription | ∅ → 1, h → ∅, 5 → 4, ∅ → ə, c → k | ʈ |
| Gujarati | `gu` | 24.8 | 10.1 | 11.3 | another transcription | aː → a, ə → ʌ, ʌ → ∅, ɪ → i, ʌ → ə | ɭ ɽ |
| Tigrinya | `ti` | 26.0 | 0.0 | 0.1 | another transcription | ə → ɐ, ɨ → ∅, β → b, χ → ħ, t → ∅ | ħ ɐ ʷ ʼ |
| Urdu | `ur` | 26.3 | 0.6 | 1.2 | another transcription | r → ɾ, i → iː, a → ʌ, ɛ → ɛː, a → ə | ɽ |
| Tamil | `ta` | 26.7 | 4.2 | 4.4 | another transcription | v → ʋ, ɹ → ɾ, n → n̪, k → kː, k → ∅ | ɾ ʋ ◌̪ |
| Lithuanian | `lt` | 26.9 | 0.2 | 1.5 | another transcription | e → ɛ, i → ɪ, u → ʊ, e → eː, e → ∅ | ŋ ɣ |
| Norwegian Bokmål | `nb` | 28.0 | 0.5 | 0.5 | another transcription | a → ə, ɛː → æ, iː → ɪ, a → ɑː, a → ɑ | c æ ɖ ɭ ɳ ʈ ◌̧ |
| Malayalam | `ml` | 28.4 | 0.3 | 0.6 | another transcription | ə → ɐ, v → ʋ, n → n̪ː, n → ∅, n → n̪ | f ɻ ʃ ʋ ◌̪ |
| Arabic (MSA) | `ar` | 30.5 | 0.0 | 2.6 | another transcription | ∅ → a, ∅ → i, ʔ → ∅, ∅ → u, a → ∅ |  |
| Vietnamese (south) | `vi-vn-x-south` | 34.1 | 0.2 | 0.2 | another transcription | ∅ → 1, ʝ → j, ∅ → o, h → ∅, ɔ → j | ʈ |
| Russian | `ru` | 39.3 | 0.0 | 0.1 | another transcription | i → ɪ, ʌ → ə, ɑ → a, ʌ → ɐ, y → ɨ | æ ɨ ɫ ʂ ʉ ʐ |
| Danish | `da` | 39.6 | 0.0 | 0.0 | another transcription | ʔ → ∅, ʌ → ɐ, ε → ɛ, t → d, k → ɡ | v æ ɕ ɶ ˀ |
| Marathi | `mr` | 45.1 | 0.5 | 0.5 | another transcription | aː → a, eː → e, oː → o, v → ʋ, ə → ʌ | æ ʋ |
| Nepali | `ne` | 46.8 | 0.1 | 0.1 | another transcription | aː → a, eː → e, ɪ → i, ə → ʌ, oː → o | ɽ |
| Uzbek | `uz` | 46.9 | 0.0 | 0.1 | another transcription | æ → a, y → i, ɑ → ɒ, ɾ → r, ʊ → u | r ɒ |
| Punjabi | `pa` | 57.3 | 0.5 | 0.5 | another transcription | a → aː, i → iː, ʌ → ə, h → ɦ, e → eː | q ɦ ɽ ʋ ʒ ˥ ˩ |
| Mandarin | `zh` | 70.1 | 0.0 | 0.0 | another transcription | i → ∅, u → ∅, 5 → ∅, o → ∅, ɜ → ∅ | x ɤ ɥ ɻ ʂ ʈ ʰ ˥ ˦ ˧ ˨ ˩ ◌̩ |
| Thai | `th` | 83.2 | 0.0 | 0.0 | another transcription | a → ∅, 2 → ∅, h → ∅, n → ∅, s → ∅ | ɔ ɕ ɤ ɯ ʰ ˥ ˦ ˧ ˨ ˩ |
| Cantonese | `yue` | 83.7 | 0.0 | 0.0 | another transcription | a → ∅, i → ∅, u → ∅, o → ∅, n → ∅ | œ ɵ ʰ ʷ ˥ ˧ ˨ ˩ ◌̩ |

<!-- /table -->

Not in the table: languages without a voice in espeak-ng, Japanese, and Burmese, where espeak-ng crashes on some lines. The limits of 5 and 15 are a choice, not a measured
border of what a listener hears. The files are [espeak_compat.tsv](espeak_compat.tsv) and [symbols.tsv](symbols.tsv).

## The symbols of each language

[symbols.tsv](symbols.tsv) has a row for each built-in language and accent: the symbols that polyg2p wrote for 10,000 sentences (without punctuation), the rare ones (less than one symbol in
10,000, mostly from names and from passages in another language), and those that espeak-ng does not write in this language. It is a list of what was seen, not a proof. A test
(`tests/symbols.rs`) fails when polyg2p writes a symbol outside it, and so does the check below. **English inside another language is read in
the sounds of that language** where polyg2p has a table for it (`SOUNDS` in `src/english_run.rs`); in the others (Swahili, Tagalog) a passage brings English symbols (`æ ð ʌ`), and text in another script brings those of the language of that script.

All symbols are in the shared vocabulary of 256 (`polyg2p.VOCAB`), but that says nothing about one language: a voice may never have seen `ʂ` in English.

## Measure it again

```console
cargo build --release
uv run tools/espeak_compat.py               # writes the two files and the table
uv run tools/espeak_compat.py --check en de # fails when a language has moved away from espeak-ng
```

The check is part of the workflow for pull requests (`.github/workflows/ci.yml`).
