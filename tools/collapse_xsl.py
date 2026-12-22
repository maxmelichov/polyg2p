"""Slavey: the gold is narrow. The tones of both sides are brought to vowel + accent; automatic detail is folded."""
import re
from collapse_nv import collapse as tones


def collapse(s):
    s = tones(s)
    for a, b in [("ʷ", ""), ("cʰ", "kʰ"), ("ɪ", "i"), ("ᵐ", "m"), ("ⁿ", "n"), ("nt", "nd"), ("ɛ", "e")]:
        s = s.replace(a, b)                       # velars are rounded before o u, fronted before e i; prenasalised stops
    s = re.sub("(?<![ptkscʃɬθ])ʰ", "h", s)        # h at the end of a syllable, written as a small letter
    return re.sub("[ʔh]$", "", s)                 # a final glottal stop or h that the entries add or drop
