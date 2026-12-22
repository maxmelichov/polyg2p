"""Folds for Quenya: Wiktionary writes one short e o i with close or open letters, double and palatal consonants as long, kʷ nʷ for kw nw,
and the older x for h before a vowel (the late pronunciation has h)."""
import re


def collapse(s):
    s = s.translate(str.maketrans("ɪʊɔɛɑ", "iuoea")).replace("l\u0325", "ɬ")
    s = re.sub(r"[nŋ]ʷ?(?=[ɡk])", "n", s).replace("tsː", "ts")
    s = re.sub(r"ʷː?w?", "w", s).replace("wi̯", "wi")
    s = re.sub(r"x(?=[aeiou])", "h", s)
    s = re.sub(r"([^\Waeiou])\1", r"\1ː", s)
    s = re.sub(r"(?<=[ɲʎcɟʲ])ː", "", s)
    return s.replace("ɲc", "nc").replace("ɲɟ", "nɟ")
