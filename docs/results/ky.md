# Kyrgyz (`ky`)

Rule file `data/rules/ky.rules`: standard (northern) Kyrgyz in Cyrillic. The spelling writes every vowel and its length;
the file adds uvular `q ʁ` against `k ɡ` (by the next vowel, `k` kept in Russian loans), `d͡ʒ t͡ʃ`, final stress.
Broad notation, `l` in all words (the velarised l of back words is not written).

Gold: WikiPron `kir_cyrl_broad` (CC BY-SA, evaluation only), dev / test split of `tools/eval_rules.py`, 2026-12-22.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER | espeak-ng `ky` lang acc / PER |
|---|---|---|---|---|
| dev | 705 | 67.9% / 7.1% | 96.3% / 0.9% | 36.9% / 19.2% |
| test | 162 | 67.3% / 8.1% | 94.4% / 1.4% | 30.9% / 21.2% |

The fold (`tools/collapse_ky.py`) is one of marks: ɑ/a, ɫ/l, c/k, ɢ/ʁ, ɾ/r. The gold has no stress marks.

Numbers, ordinals before a hyphen (`19-кылым`), units and symbols are read (cardinals: Unicode CLDR).

Known gaps: Russian loans keep their stress in speech, the file gives them final stress except in -ция; unstressed personal
endings and negation are not modelled; the lenition of б between vowels and other casual forms are not written.

Changed 2026-12-22 after the test score, for a defect seen in running text: к before a second consonant at the start of a word (only in Russian
loans: класс, кран) is [k], not [q]; dev unchanged.

Changed 2026-12-23:

* Borrowed words keep the velars `k ɡ` before back vowels (Kara 2003, p. 14, cited in en.wikipedia.org/wiki/Kyrgyz_phonology). Two signs of a borrowed word were
  added: a front vowel right before к г with a back vowel after them, which vowel harmony rules out (Америка, Арктика, республика), and for г also a
  first letter в ф ц (вагон, цыган); later in the word that letter may stand before the native dative -га, which keeps `ʁ` (Москвага, улицага). Kara speaks of Persian and
  Arabic loans; the page above gives no rule for Russian ones, so that these signs also hold for them is an extension. Dev unchanged. Loans without such a sign (космос, структура, Португалия) are still read with `q ʁ`.
* `км²` is чарчы километр (Unicode CLDR `common/main/ky.xml`); `1767-ж.` is the ordinal with жылы, whatever word follows;
  a Roman numeral before кылым is an ordinal.

## 2026-12-23

- `1995` is бир миң тогуз жүз …, `1000` alone миң; ordinals too (Unicode CLDR, number spelling: `1000: миң; 1001: << миң`).

2026-12-23, fold only: χ is one sound with x, ɛ œ ʏ are the e ø y of other entries. Dev 97.3% / 0.7% (96.3% / 0.9% with the fold before); the rules are unchanged. What is left are single entries.
