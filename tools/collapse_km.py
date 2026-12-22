"""Khmer: differences between the transcribers of the gold (Wiktionary) that the spelling does not decide."""
import re, unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    # the weak glottal closure of a short open syllable inside a word is written or not (កុមារ koʔmaː | komaː)
    s = re.sub(r"(?<=[aeiouɔɨə])ʔ(?=[ptkcɓɗmnɲŋrlsjʋhzfɡ])", "", s)
    # ei and eː are one vowel, split by series in some entries only (លេនីន leiniːn, ទេស teːh | teih)
    return s.replace("ei", "eː")
