"""Palula. Notation of the list: a long vowel is written twice (aa) and the accent stands on one half of it; the breathy consonants are
written as a consonant and h (Wikipedia "Palula language": the series is generally taken as a cluster of consonant + /h/), sometimes ʱ;
ʑ is given for the letter ǰ as dʑ or ʑ (free variants after the same source). q ~ x and f ~ pʰ stay apart: the list has both."""
import re


def collapse(s):
    s = re.sub("([aeiou]\u0303?)ː", r"\1\1", s.replace("\u0301", ""))
    return s.replace("ʱ", "h").replace("bʰ", "bh").replace("ɡʰ", "ɡh").replace("ɖʰ", "ɖh").replace("dʑ", "ʑ")
