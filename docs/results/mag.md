# Magahi (`mag`)

Rule file `data/rules/mag.rules`, Devanagari. Status: **indicative**. Speech of Patna and Gaya.

**Score.** Reference: [IE-CoR](https://github.com/lexibank/iecor) (Heggarty et al. 2023, CC BY 4.0), transcribed by the expert for the
language. Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **68.8%** of 32 words, 9.4% phone errors (without the
folds of `tools/collapse_mag.py`: 6.2%). On the other 125 (development part): 76.0% (68.8% before). Corrected from it: ड
and ढ without the dot are the flap [ɽ] after a vowel (पेड), and व is [w], as in the table of Wikipedia. Half of the remaining differences
are infinitives in which the reference keeps the vowel before -ना (देखना dekʰəna) in some verbs and not in others.

* The inherent vowel `ə` is dropped at the end after one consonant or a cluster a syllable can end with, and between
  VC and CV from the right, the same rule as Hindi.
* As Bhojpuri: `ओकर oːkəɾ`, `ओकरा okɾaː`; `श ष` = `s`, `ण` = `n`, `ऐ औ` = `əɪ əʊ`.

Checked by reading: the declaration of human rights (92 paragraphs). No letter is dropped and every symbol is in the vocabulary.

Sources: en.wikipedia.org Magahi_language (read 2026-12-22): sounds, and 30 words with IPA, of which 27 are read
alike (apart from the signs for e and for breathy stops). The place of the stress is not from a source. Number words:
E. Chan, "Numeral Systems of the World's Languages" (up to 30 and the tens; "similar to that of Bhojpuri"); 31 to 99
from UniNum (Ritchie et al. 2019, Numeralbank copy). The word for & is from the UDHR; decimal, minus and the other
symbols are the Hindi words of
Unicode CLDR.

Not checked by a native speaker; the first things to look at are the numbers between 31 and 99 and the stress.

2026-12-23: the IE-CoR list writes `t̪ d̪` for the dentals and plain `t d` for the retroflexes; `tools/cldf_gold.py` now puts `ʈ ɖ` for the plain ones (पेट, पीठ). Development part 76.0% -> 80.8% (83 words looked at 77.1 -> 80.7, 42 not looked at
73.8 -> 81.0), no rule changed. The largest group left: the vowel before the citation ending `-ना`, kept in the list after a stop or h (`काटना kɑʈənɑ`, `कहना kəhənɑ`; 6 words) and dropped after n m r l s (9 words). Not taken over: the ending is Hindi, and the
same rule would put a vowel into अपना, एतना.
