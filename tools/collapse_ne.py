"""Nepali: map polyg2p / espeak / WikiPron (narrow) output to one broad phone set.

The gold is narrow: breathy vowels, unreleased stops, glide marks, centred a (ä) are all dropped; vowel
length and ʌ/ə/ɐ are merged; ʱ and ʰ are one aspiration mark; affricates t͡s/t͡ɕ and d͡z/d͡ʑ are merged.
2026-12-23, notation only: a long consonant is written doubled (किन्नु nː = nn), and single and doubled are kept apart; t̠ d̠ are the gold's sign
for ʈ ɖ after s (अगस्ट s̠t̠); ɽ̃ is its sign for ण (गणतन्त्र); न after a retroflex stop is retroflex by place (काट्नु ʈɳ), as is written or not.
A judgement, not notation: the breathy voiced stops are joined with the plain ones, bʱ dʱ ɡʱ ɖʱ = b d ɡ ɖ (from the start) and ɽʱ = ɽ (since the
flap is kept apart from ɾ; before, both were r and rʱ was an error). So the breath of ब/भ, द/ध, ग/घ, ड/ढ is not scored.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s)
    for a, b in [("ʱ", "H"), ("ʰ", "H"), ("ᵊ", "ə"), ("t̠", "ʈ"), ("d̠", "ɖ"), ("ɽ̃", "ɳ")]:
        s = s.replace(a, b)
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    for v in "bdgɖɽ":
        s = s.replace(v + "H", v)
    s = s.replace("zH", "z")
    return s


def collapse(s):
    for a, b in [("dʑ", "dz"), ("tɕ", "ts"), ("dʒ", "dz"), ("tʃ", "ts"), ("ɑ", "a"), ("ä", "a"), ("ʌ", "ə"), ("ɐ", "ə"), ("ɪ", "i"),
                 ("ʊ", "u"), ("ɦ", "h"), ("ɾ", "r"), ("ʋ", "w"), ("ʂ", "s"), ("ʃ", "s"), ("ɕ", "s"), ("ɛ", "e"), ("ɔ", "o"),
                 ("ɭ", "l"), ("ʔ", ""), ("ɸ", "pH"), ("ɡ", "g"), ("ɑ", "a"), ("ã", "a")]:
        s = s.replace(a, b)
    for v in "bdgɖɽ":
        s = s.replace(v + "H", v)
    s = s.replace("zH", "z")
    s = re.sub(r"(t(?=s)|d(?=z)|[^aeiouə])([sz]?H?)ː", r"\1\1\2", s).replace("ː", "")
    return re.sub(r"([ʈɖɽ]H?)n", r"\1ɳ", s)
