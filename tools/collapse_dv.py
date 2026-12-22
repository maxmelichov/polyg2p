"""Dhivehi: differences between the Wiktionary transcribers."""
import re


def collapse(s):
    # one short open vowel, written a or ə (often both in one word); the same for the long one
    s = s.replace("ə", "a").replace("æ", "a")
    # s and z are apical; the sign for it is written in most entries
    s = s.replace("̺", "")
    # the labial approximant
    s = s.replace("v", "ʋ").replace("w", "ʋ")
    # alef sukun before a consonant: a long consonant, written ʔC, CC or Cː
    s = re.sub(r"([^aeiou])ː", r"\1\1", s)
    s = re.sub(r"ʔ(?=([bcdfɡhjklmnpqrstʋxzɖʈɭɲʂʃʒɾ]))", r"\1", s)
    s = s.replace("ttʃ", "tʃtʃ").replace("ddʒ", "dʒdʒ")
    # the short nasal of a prenasalised stop is written small in the gold
    for a, b in (("ᵐ", "m"), ("ᶯ", "ɳ"), ("ⁿ", "n"), ("ᵑ", "ŋ")):
        s = s.replace(a, b)
    return s.replace("r", "ɾ")
