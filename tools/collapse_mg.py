"""Malagasy, for eval_rules.py. Half of the gold (Wiktionary) is a narrow transcription of the weak final vowels.

* whispered or reduced vowels: ḁ ạ ə̥ ɐ are a, a final ʲ ʷ is the final i u;
* the glides of the diphthongs: aj aw are ai au;
* h between vowels: h, ʔ or nothing is heard, the spelling has h;
* r: trill or flap.
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[\u0325\u0323\u0303\u0302]", "", s).replace("ə", "a").replace("ɐ", "a").replace("ɑ", "a").replace("ʔ", "h")
    s = re.sub("ʲ$", "i", s)
    s = re.sub("ʷ$", "u", s).replace("ʲ", "").replace("ʷ", "")
    for a, b in [("j", "i"), ("w", "u"), ("ɾ", "r"), ("ɽ", "r"), ("ʈʂ", "tʂ"), ("ɖʐ", "dʐ"), ("ɳ", "n")]:
        s = s.replace(a, b)
    return s
