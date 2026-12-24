"""Folds for Bhojpuri and Magahi against IE-CoR: notation (length is not marked beside the quality, r or ɾ, h or ɦ, bʰ or bʱ), and a
nasal vowel for a vowel with the nasal of the next stop, which the anusvara also stands for."""
import re


def collapse(s):
    s = re.sub("([bdɡptkʈɖnmlrszɾʃ])ː", r"\1\1", s)  # a long consonant is written nː or nn
    s = s.replace("ː", "").replace("ɑ", "a").replace("ɾ", "r").replace("ɦ", "h").replace("ʱ", "h").replace("ʰ", "h").replace("c", "tʃ").replace("ɟ", "dʒ")
    s = s.replace("ɕ", "ʃ").replace("ʑ", "ʒ").replace("ᵊ", "")
    s = s.replace("dʒdʒ", "ddʒ").replace("tʃtʃ", "ttʃ")
    s = re.sub(r"[nmŋɳɲ](?=[pbtdʈɖkɡ])", "̃", s)
    return re.sub("̃+", "̃", s)
