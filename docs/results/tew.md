# Tewa (`tew`)

Rio Grande Tewa in the San Juan dictionary spelling: ay eː, ee iː, oe oː, ä æ, ph f, th θ, kh x, final n ŋ. High (acute), falling (circumflex) and low (no mark) tones after the syllable.

Notation (`tools/collapse_tew.py`): tone letters against accents only.

Numbers: R. Speirs in Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), to 100 (101 to 199 by the same pattern); above that digit by digit, 0 with the English word.
The letters of the Bible text ˀ (glottal stop), ḏ (flap, after Speirs) and the hook ̖ of nasal vowels are read. Texts without accents are read with low tones throughout.

Sources: Wikipedia (Tewa language), Speirs's notes to the numeral list.

## Scores

Gold: tew_latn_broad tew_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 84 | polyg2p | 0.0% / 94.1% | 98.8% / 0.7% |
| test | 22 | polyg2p | 0.0% / 92.8% | 100.0% / 0.0% |
