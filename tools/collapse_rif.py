"""The Tarifit gold (Wiktionary, one template for Nador) is narrow and has syllable dots; its notation is folded here."""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s).replace("ç", "ç").replace("‿", "").replace(".", "")
    s = re.sub("[̝̹]", "", s)  # raised and rounded ə before j and w
    s = re.sub("(?<![tdszlɾð])ˤ", "", s)  # emphasis is marked on every consonant of the word; kept where it is a phoneme
    s = s.replace("ʌ", "a")  # vocalised r
    return re.sub(r"((?:t͡ʃ|d͡ʒ|tʃ|dʒ|[bdtɡkqʁχfhɦħʒʃlmnɾszwjʕpv])ˤ?ʷ?)\1", r"\1ː", s)  # long consonants across a syllable dot
