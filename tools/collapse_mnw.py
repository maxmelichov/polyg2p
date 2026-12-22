"""Mon: notation of the gold, which comes from several transcribers."""
import re, unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s).replace("ː", "").replace("ˀ", "ʔ").replace("ᵊ", "ə")
    s = s.replace("̀", "̤")  # the breathy register is written a̤ or à
    s = re.sub("(?<=[ptck])h", "ʰ", s)
    # the glottal onset of a first syllable without a consonant is written or not
    s = re.sub("^ʔ(?=[əa][^ʔ]*[ptckmnŋɲrlsjwhbd])", "", s)
    # one phoneme each: ɓ ɗ are b d in many dialects (Wikipedia); the open and the central vowels have several letters
    for a, b in (("ɓ", "b"), ("ɗ", "d"), ("y", "j"), ("ɑ", "a"), ("ɜ", "ə"), ("ɤ", "ə"), ("ʌ", "ə"), ("ʊ", "o"), ("ɒ", "ɔ")):
        s = s.replace(a, b)
    return s
