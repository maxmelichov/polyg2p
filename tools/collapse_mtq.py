"""Folds for Muong against the Wiktionary list.

Tones: the list numbers the tones 1 to 7 (6, 7 are 5 and 1 in stopped syllables); the rules write contours. One contour is one number. The
evaluation drops ¹ and ² from the list as if they were pitch accents, so tones 1 and 2 are not compared.
b, đ: ɓ ɗ or b d (Wiktionary's guidelines leave it open); g: ɡ or ɣ (free variants in Wikipedia); r: ɹ or r (the guidelines ask for r).
An initial glottal stop before a vowel is written in one word of the list only.
"""


def collapse(s):
    for a, b in (("˧˦˨ʔ", "⁴"), ("˧˨˦", "³"), ("˦˨", ""), ("˧˦", "⁵"), ("˧", ""), ("⁶", "⁵"), ("⁷", ""), ("ɓ", "b"), ("ɗ", "d"), ("ɣ", "ɡ"), ("ɹ", "r")):
        s = s.replace(a, b)
    return s.lstrip("ʔ")
