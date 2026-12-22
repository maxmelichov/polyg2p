"""Folds for Lisu against Wiktionary, most of whose entries are single letters: a letter alone is its syllable with a here and the bare
sound there; tone letters once or twice, the creaky tones without ʔ, low falling as ˧˩; ɕ ʑ tɕ or ʃ j tʃ; ə or ɤ; h̃ is x before a nasal vowel."""
import re


def collapse(s):
    s = s.translate(str.maketrans("⁵⁴³²¹ɑ", "˥˦˧˨˩a"))
    s = re.sub(r"^ʔ?([^aɛeøiouyɯɤəʔw]*|w)a˧$", r"\1", s) or "a"
    s = re.sub(r"^ʔ?([ɛeøiouyɯɤə])˧$", r"\1", s).replace("ʔ", "")
    s = re.sub(r"([˥˦˧˨˩])\1", r"\1", s).replace("˨˩", "˧˩")
    return s.replace("ɕ", "ʃ").replace("ʑ", "j").replace("ə", "ɤ").replace("ɣ", "ɦ").replace("w~u", "w")
