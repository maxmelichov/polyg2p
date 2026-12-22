"""Differences between the transcribers of the Coptic gold (Wiktionary), folded in the `lang` score."""
import re


def collapse(s):
    s = re.sub(r"\((.*?)\)", "", s)  # the optional e before a cluster and glottal stops: (e)psit
    s = s.replace("ɪ", "j").replace("ʊ", "w")  # aɪ̯, naʊ̯: glides written as non-syllabic vowels
    return re.sub("(?<=[aeou])i(?![aeou])", "j", s).replace("ɾ", "r")
