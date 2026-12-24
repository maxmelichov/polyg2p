"""Juǀʼhoan. Notation only: the list writes the parts of a click with small raised letters (ᵏǀ ᶢᵏǀᵡʼ ᵑǀ), the rules with full letters (ǀ ɡǀχʼ ŋǀ); a raised k
is the closure that every plain click has. The list has tone marks on a few words, the spelling table of the source has none."""
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = "".join(c for c in s if c not in "\u0301\u0300\u0361ᵏ ")
    return s.replace("ᶢ", "ɡ").replace("ᵑ", "ŋ").replace("ᵡ", "χ")
