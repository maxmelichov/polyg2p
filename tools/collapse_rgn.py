"""Romagnol: notation of the glides and of doubled letters by the one main contributor."""
import re


def collapse(s):
    s = s.replace("j", "i").replace("w", "u").replace("ŋ", "n")
    s = s.replace("ʎi", "ʎ").replace("dʒi", "dʒ")                  # i that only softens the consonant
    s = re.sub(r"([^aeiouɐɛɔɤ])\1", r"\1", s)                      # doubled letters copied from the spelling
    return s.replace("ɲː", "ɲ")
