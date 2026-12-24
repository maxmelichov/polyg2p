"""Pwo Karen: notation of the gold, which marks the tones with accents."""
import re, unicodedata

TONE = {"̀": "˩", "́": "˥", "̂": "˥˩"}


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    # an accent becomes the tone letter behind the rhyme
    s = re.sub("([aeiouɪʊɔɛəɨɯ])([̀́̂])([iuɯʊɪ]?ɴ?)", lambda m: m[1] + m[3] + TONE[m[2]], s)
    # the scorer may have made tone letters of the accents already, right behind the vowel that had them
    s = re.sub("([aeiouɪʊɔɛəɨɯ])(˥˩|˩|˥)([iuɯʊɪ]ɴ?|ɴ)", r"\1\3\2", s)
    # ɪ ʊ are e o (one phoneme each in the table of Western Pwo); also in the diphthongs
    return s.replace("aɪ", "ai").replace("eɪ", "ei").replace("oʊ", "ou").replace("ɪ", "e").replace("ʊ", "o")
