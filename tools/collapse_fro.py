"""Old French: notation of one reconstructed phoneme, by contributor and by century."""
import re


def collapse(s):
    s = s.replace("ː", "")                                          # length of e from Latin a, only some mark it
    for a, b in [("j", "i"), ("w", "u"), ("ɾ", "r"), ("ʷ", "u"),    # glides, r
                 ("dʒ", "ʒ"), ("tʃ", "ʃ"), ("ts", "s"), ("dz", "z"),             # affricates before / after about 1200
                 ("θ", ""), ("ð", "")]:                             # early dental fricatives, lost by the period
        s = s.replace(a, b)
    s = s.replace("ii", "i")                                        # loial: oi̯j or oj
    return re.sub("̃", "", s)                                       # vowel nasality, automatic before n m
