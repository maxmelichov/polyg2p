"""Saraiki: differences of notation in the gold (several transcribers)."""
import re

PAIRS = [
    ("̪", ""),  # t d with or without the dental mark
    ("̚", ""), ("ˑ", "ː"), ("̈", ""),  # an unreleased stop, half length, centring: phonetic detail
    ("ɑ", "a"), ("aː", "a"), ("a\u0303ː", "a\u0303"), ("ʱ", "ʰ"), ("ɦ", "h"), ("ᶑ", "ɗ"),  # one phoneme, two letters
    ("v", "ʋ"),  # Wikipedia: v, half of the entries ʋ
    ("ɲd͡ʒ", "nd͡ʒ"), ("ŋd͡ʒ", "nd͡ʒ"),  # n before d͡ʒ
]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # a nasal vowel before a stop, with or without the nasal consonant
    s = re.sub("(\u0303ː?)[nmŋ]", r"\1", s)
    s = re.sub(r"([aeɛioɔuəɪʊ])(ː?)[nmŋ](?=[bdɖɡkptʈ])", "\\1\u0303\\2", s)
    s = re.sub(r"i(?![ː\u0303])", "ɪ", s)  # a short i or u is the lax vowel, some entries write i u
    s = re.sub(r"u(?![ː\u0303])", "ʊ", s)
    # length of the consonant as a mark or as two letters
    return re.sub(r"([bcdfɡkptʈɖsnlɾ])([ʰ]?)ː", r"\1\1\2", s)
