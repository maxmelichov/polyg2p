"""Notation of the Nynorsk gold (several transcribers, several dialects)."""
PAIRS = [
    # one phoneme, two letters: the transcribers do not agree on them
    ("ɑ", "a"), ("ʋ", "v"), ("ʂ", "ʃ"), ("ɾ", "r"),
    # diphthongs: ei [æɪ] [ɛɪː], au [æʉ] [œʊː], øy [œʏ]; some mark them long
    ("ɛɪ", "æɪ"), ("œʊ", "æʉ"), ("œʉ", "æʉ"), ("ɪː", "ɪ"), ("ʊː", "ʊ"), ("ʏː", "ʏ"),
    # the quality of a short vowel follows from its length; half of the gold writes [i y u e ø o] for it
    ("ɪ", "i"), ("ʏ", "y"), ("ʊ", "u"), ("ɛ", "e"), ("œ", "ø"), ("ɔ", "o"),
    # unstressed e is one sound; some entries write [e] or [ɛ] for it, or a syllabic n l
    ("n\u0329", "en"), ("l\u0329", "el"), ("ə", "e"),
    # r + dental written as a cluster (the west) or as a retroflex (the east)
    ("ʂʈ", "ʃt"), ("ʃʈ", "ʃt"), ("ʈ", "rt"), ("ɳ", "rn"), ("ɖ", "rd"), ("ɭ", "rl"), ("rʃ", "ʃ"), ("rs", "ʃ"),
    # e and æ are one sound before r (berg [bɛrɡ] [bærɡ])
    ("ær", "er"), ("æːr", "eːr"),
    # the flap of the east for l
    ("ɽ", "l"),
]
_C = "bdfɡhjklmnŋprstvçʃ"


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # consonant length (it follows from the short vowel) is written, doubled or left out
    out = ""
    for c in s:
        if c == "ː" and out[-1:] in _C or c in _C and out[-1:] == c:
            continue
        out += c
    return out
