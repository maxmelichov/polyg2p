"""Waigali. č š are written t͡ʃ ʃ in most words of the list and t͡ɕ ɕ in others: two notations for one letter, as in the source (tɕ ɕ in the sound table).
The second part of äy ey is written both j and i̯. ë is ə and ɘ. One word has ʋ for v, all others β."""
import re


def collapse(s):
    s = s.replace("ɕ", "ʃ").replace("ɘ", "ə").replace("ʋ", "β")
    return re.sub("([aeiouæøy]ː?)(?:i̯|i(?=[^ː\u0303]|$))", r"\1j", s)
