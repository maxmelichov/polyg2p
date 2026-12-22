"""Laz: the vowels and r are written with other letters, and some entries are from dialects that drop r between vowels."""
import re


def collapse(s):
    for x, y in [("ɑ", "a"), ("ɔ", "o"), ("ɛ", "e"), ("ɹ", "r"), ("ɾ", "r"), ("ŋ", "n"), ("m̥", "m"), ("n̥", "n"),
                 ("kʲʰ", "kʲ"), ("kʲ", "kʰ")]:
        s = s.replace(x, y)
    return re.sub(r"(ts|tʃ)ʰ", r"\1", s)  # one voiceless affricate against the ejective
