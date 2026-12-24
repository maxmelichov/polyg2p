"""Folds for Karakalpak in Cyrillic: the letter for a, a narrow transcription in brackets."""
import re


def collapse(s):
    s = re.sub("\\(.*?\\)", "", s).replace("ɑ", "a").replace("\u031e", "").replace("ʰ", "")
    return s
