"""Khiamniungan: the word list writes the tones in superscript digits and wavers between two letters for the same vowel."""
import re

# the evaluation drops ¹ ² before it calls this file, so ³¹ and ³² (the low tone, ³² in checked syllables) come as ³, ⁵² as ⁵
TONE = {"³³": "˧", "³": "˧˩", "⁵⁵": "˥", "⁵": "˥˨"}


def collapse(s):
    s = re.sub("³³|³|⁵⁵|⁵", lambda m: TONE[m[0]], s)
    # one phoneme each in the vowel table (i, e, a, o, u): the transcribers write both letters for the same words
    for a, b in ("ɪi", "ʊu", "ɛe", "ɔo", "ɑa"):
        s = s.replace(a, b)
    return s
