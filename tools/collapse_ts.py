"""Tsonga, for eval_rules.py. Gold: the NCHLT-inlang dictionary (rules checked by practitioners, broad phone set).

* the dictionary marks no syllabic nasals and liquids and writes n before a velar (nk, ng, nq);
* its phone set has one voiceless affricate for ts and c, tsh and ch; the language has two (tʃ, ts);
* dz is [dz] or a weakly whistled [dʐ], by speaker.
"""
import re


def collapse(s):
    s = s.replace("\u0329", "")
    s = re.sub("[ŋɲɳ](?=[kɡxǃǀǁdtʈɖŋ])", "n", s)
    s = s.replace("ts", "tʃ").replace("dʐ", "dz")
    return s
