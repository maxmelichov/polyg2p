"""Broad phone collapse for European Portuguese (polyg2p pt-pt / espeak pt / Wiktionary Portugal, WikiPron po).

The common step already removed stress marks, tie bars and nasal tildes. Merged
because the sources only write them differently: spirant and stop b d g, dark l,
the r symbols, off-glides, ei = ɐj, nasal vowel spellings, e before a palatal
(tenho, espelho: e / ɐ / ɐj), ou = o, and the lost or kept first vowel of
es- + consonant. Kept apart, because they are what makes the accent: a / ɐ,
e / ɛ / ɨ / i, o / ɔ / u, coda ʃ / ʒ.
"""
import re, unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s).replace("̃", "")
    s = s.replace("ʲ", "").replace("ʷ", "").replace("ː", "").replace("ɾə", "ɾ").replace("̯", "").replace("̞", "")
    s = s.replace("β", "b").replace("ð", "d").replace("ɣ", "ɡ").replace("ɫ", "l").replace("ɑ", "a")
    s = s.replace("ʊ", "u").replace("ɪ", "i").replace("j", "i").replace("w", "u").replace("y", "i")
    s = re.sub(r"[ɹɻr]", "ɾ", s)
    s = re.sub(r"[ʀxχhɦ]", "ʁ", s)
    s = s.replace("ɐi", "ei")
    # espeak spells a nasal vowel with ŋ or m, en/em with an off-glide
    s = re.sub(r"ei(?=[ŋm](?:[^aeiouɐɛɔɨ]|$))", "e", s)
    s = re.sub(r"(?<=[aeiouɐɛɔɨ])m(?=[pb])", "", s)
    s = s.replace("ŋ", "")
    s = re.sub(r"ei$", "e", s) if s.endswith("ei") else s
    s = re.sub(r"[eɐ]i?(?=[ɲʎ])", "e", s)
    s = re.sub(r"ei(?=[ʃʒ])", "e", s)
    s = re.sub(r"^[iɨe]?(?=[ʃʒ][^aeiouɐɛɔɨ])", "", s)
    s = s.replace("ou", "o")
    s = re.sub(r"(.)\1", r"\1", s)
    return s
