"""Dakota: notation of the friction release, uvular a, open e o, length and pitch in the gold."""
import re


def collapse(s):
    s = re.sub("[ːˑ́]", "", s)                        # no phonemic length; pitch = stress
    s = s.replace("ʔ", "") if s.startswith("ʔ") else s
    for a, b in [("ˣ", "x"), ("tχ", "tx"), ("kχ", "kx"), ("pχ", "px"), ("ɪ", "i"), ("ɔ", "o"), ("ɛ", "e"),
                 ("ʊ", "u"), ("ə̃", "ã"), ("ɑ", "a"), ("ɣ", "ʁ")]:  # exact vowel quality; ǧ as uvular or velar
        s = s.replace(a, b)
    return s
