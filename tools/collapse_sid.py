"""The Sidamo gold writes a long consonant with a length mark or as a double letter, and long r as a trill or a tap, by editor."""
import re


def collapse(s):
    s = re.sub(r"((?:t͡ʃ|d͡ʒ|tʃ|dʒ|[bdɗtkɡfshmnɲlɾrwjzʃpʔ])ʼ?)\1", r"\1ː", s)
    return re.sub(r"([tkp])\1ʼ", r"\1ʼː", s).replace("ːʼ", "ʼː").replace("ɾː", "rː")
