"""Folds for South Sámi against NorthEuraLex: symbols only one side writes; stops have no voicing contrast."""
import re

SAME = str.maketrans("ɛɔʌɒβœɵɑbdɡ", "eooavøʉaptk")  # b d g are plain [p t k] (Wikipedia); the reference voices them inside a word


def collapse(s):
    s = re.sub(r"dh$", "t", s)  # -dh of the infinitive: [t] here, spelled out letter by letter in the reference
    s = s.translate(SAME).replace("æː", "aː").replace("ʉa", "ʉ")
    s = re.sub(r"([ptkbdɡ])ʰ?(?=[ptk])", lambda m: m[1], s)
    s = re.sub(r"(.)\1", r"\1ː", s)
    return re.sub(r"t([sʃ])ː", r"tː\1", s)  # a long affricate: the mark after its first or its second part
