"""Odia: the Wiktionary transcriptions follow the letters where speech has another cluster."""
import re


def collapse(s):
    # କ୍ଷ is kʰj in speech (general knowledge, no source read), spelled out as ks in the gold; ଜ୍ଞ is ɡj, spelled out as dʒn
    s = s.replace("ks", "kʰj").replace("dʒn", "ɡj")
    # ହ୍ନ ହ୍ମ are nh mh in speech
    s = re.sub("h([nɳm])", r"\1h", s)
    # anusvara before s, h, j or at the end: ŋ, or nasality of the vowel
    s = re.sub(r"([aeiouɔ])ŋ(?=[shj]|$)", "\\1\u0303", s)
    # ɲ is written nʲ or n before a palatal stop
    return s.replace("nʲ", "ɲ").replace("ntʃ", "ɲtʃ").replace("ndʒ", "ɲdʒ")
