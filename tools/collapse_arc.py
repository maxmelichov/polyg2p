"""Differences between the transcribers of the Aramaic gold (Wiktionary), folded in the `lang` score."""
import re


def collapse(s):
    s = re.sub(r"\(.*?\)", "", s)
    s = re.sub("(?<=[aeiouɑɛɔɪə])ː", "", s)  # vowel length is not in the points
    s = re.sub(r"([^aeiouɑɛɔɪə])ː", r"\1\1", s)  # long consonant: ː or written twice
    s = s.replace("ă", "a").replace("ĕ", "ɛ").replace("ə", "")  # the vocal sheva is optional in the gold
    s = re.sub("ʔ$", "", s)  # a final silent aleph is transcribed by one editor
    return s.replace("ɑ", "a").replace("æ", "a").replace("χ", "x")
