"""Differences the spelling cannot decide in the bcl gold (tools/eval_rules.py)."""
import re

PAIRS = [
    # the glide of iy, uw before a vowel: written or left out for the same kind of word (siya sija ~ sia)
    ("ija", "ia"), ("ijo", "io"), ("ije", "ie"), ("uwa", "ua"), ("uwe", "ue"), ("uwi", "ui"),
    # ñ, ll and ts of loans: ɲ ~ nj, ʎ ~ lj, tʃ ~ ts between entries
    ("ɲ", "nj"), ("ʎ", "lj"), ("tʃ", "ts"), ("dʒ", "dj"),
]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # the final glottal stop is a property of the word that the everyday spelling leaves out
    return re.sub("ʔ$", "", s)
