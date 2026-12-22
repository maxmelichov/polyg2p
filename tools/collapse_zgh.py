"""The Tamazight gold in Tifinagh writes a long consonant as a double letter, and ɣ x for the sounds described as uvular ʁ χ."""
import re


def collapse(s):
    s = s.replace("ɣ", "ʁ").replace("x", "χ")
    return re.sub(r"([bdɡtkqʁχfhħʒʃlmnrszwjʕ]ˤ?)\1(ʷ?)", r"\1\2ː", s)
