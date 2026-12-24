"""Folds for Veps against NorthEuraLex: symbols only one side writes, and allophones the spelling decides."""
import re

SAME = str.maketrans("ɛɔʊʏœ", "eouyø")  # one mid and one close series in Veps; the reference writes the lax letters


def collapse(s):
    s = s.translate(SAME)
    s = re.sub(r"ʲ(ː?)(?=[eiyæø])", r"\1", s)  # consonants are soft before front vowels; the reference marks only the written ʹ
    s = re.sub(r"(?<=[ɑeiouyæø])j(?![ɑeiouyæø])", "i", s)  # the second part of a diphthong
    return s.replace("x", "h")  # h before a consonant
