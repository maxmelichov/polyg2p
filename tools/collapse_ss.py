"""Swati, for eval_rules.py. Gold: the NCHLT-inlang dictionary (rules checked by practitioners, broad phone set).

* the dictionary marks no syllabic nasals and liquids and writes n before a velar (nk, ng, nq);
* its phone set has no implosive: b and bh are both b;
* ch is written ǀɦ, one phone set entry for h and ɦ, which speakers vary.
"""
import re


def collapse(s):
    s = s.replace("\u0329", "")
    s = re.sub("[ŋɲɳ](?=[kɡxǃǀǁdtʈɖŋ])", "n", s)
    s = s.replace("ɓ", "b").replace("ǀɦ", "ǀʰ").replace("ɦ", "h")
    return s
