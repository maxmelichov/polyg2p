"""Differences the spelling cannot decide in the war gold (tools/eval_rules.py)."""
import re

PAIRS = [
    # the automatic glottal stop between two vowels: some entries write it (naʔimas), some do not (saan, balaod)
    ("aʔa", "aa"), ("iʔi", "ii"), ("aʔo", "ao"), ("uʔa", "ua"),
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
