"""Bengali: map polyg2p / espeak / WikiPron (broad, Rarh) output to one broad phone set.

Merged: glide marks (i̯ e̯ o̯ u̯ -> j w), gemination (doubled and ː both become one consonant: the gold
spells it both ways), the Dhaka list's t͡ɕ d͡ʑ (= t͡ʃ d͡ʒ), i / u / o before a vowel and the glide (kɔria, kɔrja; paoa, pawa), dental marks, aspiration spelling, ɾ/r/ɹ/ɽ, ʃ/s/ɕ is NOT merged (the s/ʃ rule is scored).
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s)
    s = s.replace("̯", "̯")
    for a, b in [("i̯", "j"), ("e̯", "j"), ("o̯", "w"), ("u̯", "w"), ("ʱ", "H"), ("ʰ", "H"), ("̃", "N")]:
        s = s.replace(a, b)
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    return s


def collapse(s):
    for a, b in [("tɕ", "tʃ"), ("dʑ", "dʒ"), ("ʲ", ""), ("ɑ", "a"), ("ä", "a"), ("ɦ", "h"), ("ɾ", "r"), ("ɹ", "r"), ("ɽ", "r"), ("ɟ", "dʒ"), ("ʤ", "dʒ"), ("ɛ", "e"), ("æ", "e"),
                 ("‿", ""), ("ɖ", "d"), ("ʈ", "t"), ("ɳ", "n"), ("ɲ", "n"), ("ʔ", ""), ("ŋ", "n"), ("j", "j")]:
        s = s.replace(a, b)
    s = s.replace("ː", "")
    s = re.sub(r"(.H?)\1", r"\1", s)
    s = re.sub(r"(?<=[^aeiouɔN])i?j?(?=[aeouɔ])", lambda m: "j" if m.group() else "", s)
    s = re.sub(r"[ou](?=[aeɔ])", "w", s)
    return s
