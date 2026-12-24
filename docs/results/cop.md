# Coptic, church Bohairic (`cop`)

Rule file `data/rules/cop.rules`: Bohairic in the Greco-Bohairic pronunciation of the Coptic Orthodox church, the one spoken today
(`ⲣⲱⲙⲓ` rˈomi, `ⲫⲛⲟⲩϯ` with f, `ϫ` d͡ʒ or ɡ, `ⲏ` i). Sahidic and the reconstructed classical or Old Bohairic sounds are different
readings of the same letters and are not covered. Numbers in the Bohairic forms. Letter values: "The Coptic Language",
lectures of the Coptic Orthodox Diocese of the Southern United States; Arabic Wikipedia "اللغة القبطية"; checked against the dev part of the gold.

**Status: indicative.** WikiPron `cop_copt_broad` mixes seven varieties of the same words, so the gold is the 110 words of the
kaikki.org extract tagged Greco-Bohairic (`tools/kaikki_gold.py --only Greco-Bohairic`).

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 92 | 75.0% / 7.7% | 84.8% / 4.9% |
| test (one look) | 18 | 72.2% / 8.3% | 83.3% / 6.0% |

Folded (`tools/collapse_cop.py`): optional sounds in brackets, glides written as vowels. Known gaps: Greek loans (`ⲭ` is k; the church reads
x or ʃ in Greek words, which is done for ⲭⲉⲣⲉ, ⲭⲣⲓⲥⲧⲟⲥ and ⲁⲣⲭⲏ- only), stress in names, abbreviated sacred names. No espeak voice.

Numbers: L. Eccles, "Outline of Bohairic Coptic Morphology" (coptic.org), and Fr. J. Nadian, "The Coptic Language", lesson 9 (saintbishoy.ca): 50 ⲧⲉⲟⲩⲓ,
60 ⲥⲉ, 70 ϣ̀ⲃⲉ, 80 ϧⲁⲙⲛⲉ, 90 ⲡⲓⲥⲧⲉⲟⲩⲓ, a million ϣⲟ ⲛ̀ϣⲟ. The ⲛⲉⲙ "and" that the lesson puts into some long numbers is left out, but for 1002, which would sound like 2000.

