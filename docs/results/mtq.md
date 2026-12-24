# Muong (`mtq`)

Rules in `data/rules/mtq.rules`, Mường Bi in the Vietnamese-based spelling (`w`, `tl`, final `l`). One tone per syllable, written as a contour after it:
no mark ˧, huyền ˦˨, hỏi ˧˨˦, sắc ˧˦, ngã ˧˦˨ʔ.

**Score.** WikiPron `mtq_latn_broad`, development part (152 words): 96.7%, 1.5% phone errors with `tools/collapse_mtq.py`. Without it 0%, because the
list numbers the tones. Tones 1 and 2 are not compared (the evaluation drops ¹ ²).

Sources: Wikipedia "Mường language", Vietnamese Wikipedia "Tiếng Mường"; Wiktionary "Muong entry guidelines"; E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy).

The alphabet that Thanh Hóa approved in 2026 (decision 2677/QĐ-UBND, qppl.thanhhoa.gov.vn, in Vietnamese) doubles vowels before some finals (`khuuch`, `thâẩp`, `lưưc`: one vowel) and writes `t'r` for tr: both are read.

## Known gaps

* The tone marks of the newspaper Hòa Bình điện tử (a̒, ê̠) are not read. `uô` is uə (Wikipedia); the list has wo in two words.
* Thanh Hóa has a tone more, written with a double acute (`mo”n`), and keeps nặng apart: neither is read, the sounds are those of Hòa Bình.
* No words for %, & or the decimal separator.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **95.2%** of 42 words, 2.0% phone errors (without the folds of `tools/collapse_mtq.py`: 0.0%).
