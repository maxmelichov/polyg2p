"""Folds for Old Church Slavonic against IE-CoR and Wiktionary: open or close letters for one mid series, and three points on
which the sources differ (щ is [ʃt] in the eastern reading of this file, [ʃtʃ] in IE-CoR; a glide before a word-initial и)."""
import re


def collapse(s):
    s = s.translate(str.maketrans("ɑɔɛ", "aoe")).replace("ʃtʃ", "ʃt")
    s = re.sub(r"^ji", "i", s)
    # ръ рь лъ ль between consonants: a syllabic r l or a real yer; the spelling is the same
    s = re.sub(r"([rl])\u0329ʲ", r"\1ɪ", s)
    return re.sub(r"([rl])\u0329", r"\1ʊ", s)
