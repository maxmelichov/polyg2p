"""Folds for Lule Sámi against NorthEuraLex, which writes the diphthongs, the voicing and the lengths in its own way."""
import re

C = r"[^\Wɑeiouøyɔː]"


def collapse(s):
    s = s.replace("aː", "ɑ").replace("a", "ɑ")  # a á: ours [a aː], theirs [ɑ a]; read off the letter by both, so not compared
    s = s.replace("ʊuɔ", "uo").replace("uɔɑ", "oɑ").replace("uɔ", "uo").replace("ʊ", "u").replace("ɛ", "e").replace("æː", "eɑ")  # uo oa o u e ä
    s = s.replace("dʒ", "tʃ").replace("dz", "ts").replace("ɟ", "tʃ").replace("ʎ", "lj").replace("ɲ", "nj")  # dj dts lj nj
    s = s.translate(str.maketrans("bdɡw", "ptkv"))  # voiced only in the third quantity (here) or as spelled (there); v is w in a coda
    s = re.sub(rf"({C})ʰ", r"\1", s)
    s = s.replace("tːj", "tʃː").replace("sːj", "ʃː")  # ddj ssj, spelled out letter by letter in the reference
    s = re.sub(rf"(tʃ|lj|nj|{C})ː?\1", r"\1ː", s)  # a double consonant
    s = re.sub(rf"({C})ː(?={C})", r"\1", s)  # third quantity of a cluster: marked on its first member here,
    s = re.sub(rf"(?<={C})({C})ː", r"\1", s)  # on its last member there; both follow from the spelling
    return s.replace("eː", "e")
