"""Navajo: the gold writes the tones as accents on the vowels; both sides are brought to vowel + accent."""
import re

HIGH, LOW, FALL, RISE = "́", "̀", "̂", "̌"
PAIRS = [("˥˩", FALL), ("˩˥", RISE), ("˥", HIGH), ("˩", LOW)]


NOTATION = [("hw", "xʷ"), ("hʷ", "xʷ"),  # hw is written both ways
            ("tl", "tɬ")]                # dl: the unaspirated lateral affricate


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    for a, b in NOTATION:
        s = s.replace(a, b)
    # our tone stands at the end of the syllable; move it to the vowel
    s = re.sub("([̀́̂̌])ː", "ː\\1", s)
    s = re.sub("([ɑɛɪoieuaɔn])([̩̃ː]*)([^ɑɛɪoieuaɔ̀-̂̌]*?)([̀́̂̌])", "\\1\\2\\4\\3", s)
    return s
