"""Kashmiri. The gold mixes hands: ɾ and r, w and ʋ (v), ɪ ʊ and i u, ɑː and aː, dental t̪; a nasal vowel, a nasal
consonant or both for نٛ and ں before a consonant (اَنٛگ ãɡ, دَنٛد dãnd, سَنٛگتَر saŋɡtar)."""
import re


def collapse(s):
    for x, y in (("ɾ", "r"), ("w", "ʋ"), ("v", "ʋ"), ("ɪ", "i"), ("ʊ", "u"), ("ɑ", "a"), ("ɳ", "n"), ("ŋ", "n")):
        s = s.replace(x, y)
    s = re.sub("̃(ː?)n(?=[tdkɡʈɖ])", r"̃\1", s)
    return re.sub("([aeiouɔəɨ])(ː?)n(?=[tdkɡʈɖ])", "\\1̃\\2", s)
