"""Kali'na: a narrow gold with up to four variants of a word (two villages)."""
import re


def collapse(s):
    for a, b in [("ɺ̢", "ɽ"), ("ɾ", "ɽ"), ("β", "ʋ"), ("w", "ʋ"),       # r; w
                 ("kʲ", "c"), ("ttʃ", "tʲ"), ("hc", "htʲ"), ("dʝ", "dʒ"), ("ʝ", "j"), ("ð", "j")]:
        s = s.replace(a, b)
    s = re.sub("(?<=[aeiouɨ])[bdɡ](?=[aeiouɨ])", lambda m: dict(b="p", d="t", ɡ="k")[m[0]], s)  # optional voicing
    s = re.sub("(?<=[aeiouɨ])[bdɡ](?=[aeiouɨ]ː)", lambda m: dict(b="p", d="t", ɡ="k")[m[0]], s)
    return s
