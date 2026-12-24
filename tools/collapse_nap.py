"""Neapolitan: phonetic detail and notation of one phoneme in the gold."""
import re


def collapse(s):
    for a, b in [("ɐ", "ə"), ("ă", "ə"), ("ĕ", "ə"), ("ĭ", "ə"), ("ŏ", "ə"), ("ŭ", "ə"),     # the final reduced vowel
                 ("ä", "a"), ("ɑ", "a"), ("ʊ", "u"), ("ɪ", "i"), ("ɫ", "l"), ("β", "v"),
                 ("ð", "r"), ("ɾ", "r"), ("ɣ", "ɡ"), ("ʝ", "ʎ"), ("ŋ", "n"), ("ɱ", "n"), ("ɲdʒ", "ndʒ"),
                 ("c", "kj"), ("j", "i"), ("w", "u")]:
        s = s.replace(a, b)
    s = s.replace("kiki", "kki")                    # cchi: cc or kːj
    s = re.sub(r"(?<=[aeiouɛɔə])ː", "", s)          # length of a stressed open vowel, automatic
    s = re.sub(r"(ts|tʃ|dʒ|dz)ː", lambda m: m[1][0] + m[1], s)
    return re.sub(r"(.)ː", r"\1\1", s)
