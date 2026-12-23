# Turkmen (`tk`)

Rule file `data/rules/tk.rules`: standard Turkmen, Latin alphabet. s z = `θ ð`, `q ʁ` in back words (`ɢ` at the start), final
devoicing, final stress except before -my and the negation.

**Vowel length is phonemic and not in the spelling** (at `ɑt` horse, `ɑːt` name). The file writes it for ä, üý, iý, the present -ýar,
-man, Persian and Arabic loan shapes, and about 50 frequent stems with a Common Turkic long vowel. Length missing on
other stems is most of the remaining error, and it is not folded in the score.

Gold: WikiPron `tuk_latn_broad` + `tuk_latn_narrow` (CC BY-SA, evaluation only), 2026-12-22.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER | espeak-ng `tk` lang acc / PER |
|---|---|---|---|---|
| dev | 381 | 51.7% / 13.3% | 70.6% / 6.5% | not measured |
| test | 108 | 52.8% / 12.7% | 65.7% / 7.9% | 30.6% / 18.9% |

What it would take: a stem lexicon with length under a free licence.

## 2026-12-23: long suffixes, b between vowels

Long vowels of the suffixes -lap -waç -baz -dar -zar -zat -stan -nama -zada -hor -ýança; b between voiced sounds is `β`: H. Yıldırım, "Türkmen
Türkçesinde Okuyuş ve Söyleyiş Kuralları" (Akademik Dil ve Edebiyat Dergisi 8/1, 2024, dergipark.org.tr/tr/download/article-file/3756506).
`tools/collapse_tk.py` takes b and β before a vowel for one sound, because the entries write either.

| dev, 381 words | broad acc / PER | lang acc / PER |
|---|---|---|
| before | 53.0% / 12.8% | 70.3% / 6.7% |
| after | 51.7% / 13.3% | 70.6% / 6.5% |

The change follows the source, not the score: the broad figure falls because most entries write b.
