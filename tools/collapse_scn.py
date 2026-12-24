"""Sicilian: length is written twice (kk) or long (kː); one file is phonetic; regional and phonetic variants of one phoneme."""
import re


def collapse(s):
    for a, b in [("ɪ", "i"), ("ʊ", "u"), ("ɑ", "a"),              # unstressed i u, phonetic
                 ("c\u0327", "ʃ"),                               # ci- from Latin FL (ciuri): ç in the west, ʃ or tʃ elsewhere
                 ("dʑ", "dʒ"), ("tɕ", "tʃ"), ("ɕ", "ʃ"), ("ʲ", ""),
                 ("ʝ", "ɡj"), ("ɟɡj", "ɡɡj"), ("ɟː", "ɡɡj"), ("cː", "kkj"),
                 ("c", "kj"), ("ɟ", "ɡj"),                        # chi, ggh(i): c ɟ or kj ɡj
                 ("ɣ", "ɡ"), ("ŋ", "n"), ("ɱ", "m"),
                 ("ɽ", "ɹ"), ("ʂ", "s"), ("ʃɹ", "sɹ"),            # tr, str: one retroflex cluster, five spellings
                 ("ʐ", "r"), ("ɾ", "r"),                          # initial r and rr: fricative or trill
                 ("w", "u")]:
        s = s.replace(a, b)
    s = re.sub(r"(?<=[aeiouɛɔ])ː", "", s)                         # vowel length under stress
    s = re.sub(r"(?<![td])[ʃʒ](?=[ptkbdɡmnv])", "s", s)                    # s before a consonant is ʃ in part of the island
    s = re.sub(r"z(?=[bdɡmnv])", "s", s)
    s = re.sub(r"(ts|tʃ|dʒ|dz)ː", lambda m: m[1][0] + m[1], s)
    s = re.sub(r"(.)ː", r"\1\1", s)
    s = re.sub(r"kjkj", "kkj", s)
    s = re.sub(r"ɡjɡj", "ɡɡj", s)
    s = re.sub(r"^(r|ʃ|ɡ|b|t(?=ts)|d(?=dʒ))\1?(?=\1|ts|dʒ)", "", s)      # r ʃ z b soft g and gghi are long at the start of a word by rule; written in few entries
    return s.replace("ji", "i").replace("j", "i")
