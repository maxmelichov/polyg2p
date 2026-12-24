"""Manx: the gold mixes a phonemic transcription (Lewin's) with recordings of the last speakers, mostly without saying which."""
import re


def collapse(s):
    s = s.replace("̃", "")  # nasal vowels beside m n, in the recordings only
    s = re.sub("ᵇ|ᵈ|ᶢ", "", s)  # pre-occlusion is optional (Wikipedia "Manx language")
    s = s.replace("ð", "d").replace("ʒ", "ʃ") if "dʒ" not in s else s.replace("ð", "d")  # optional weakening between vowels
    # one phoneme for eay ea ei uy: "/əi/ > iː, ɛː ɯː", southern and northern values
    s = s.replace("ɨə", "əː").replace("ɯː", "əː").replace("yː", "əː").replace("əːi", "əi")
    # open or close letter for the same e and o
    s = s.replace("ɛ", "e").replace("ɔ", "o")
    return s
