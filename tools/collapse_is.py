"""Icelandic: differences between transcribers that the spelling cannot decide."""
import re

PAIRS = []
V = "aɛɪiɔʏœuy"


def collapse(s):
    # consonant length follows from the short vowel before it; the pronunciation dictionary leaves it out
    s = re.sub(rf"([^{V}])ː", r"\1", s)
    # final l, n after a stop: the voiceless sound is written by some and not by others
    s = re.sub(r"([ptksfr])([lnr])̥($|s)", r"\1\2\3", s)
    # r before a voiceless consonant, nasals before k: devoicing is written narrowly or not at all
    s = re.sub(r"r̥(?=[ptksfθhcx])", "r", s)
    s = re.sub(r"([ŋɲ])̥", r"\1", s)
    # bæjar, eyja, hagi: a diphthong before j is written long or short
    s = re.sub(r"ː(?=j)", "", s)
    # x, gs: both xs and ks are standard (the overview gives ks for speakers under 60)
    s = s.replace("xs", "ks")
    # length is marked in the first syllable only, or also in later members of a compound
    m = re.match(rf"[^{V}]*[{V}]+ː?", s)
    if m:
        s = s[: m.end()] + s[m.end():].replace("ː", "")
    return s
