"""Southern Ndebele, for eval_rules.py. Gold: the NCHLT-inlang dictionary (rules checked by practitioners, broad phone set).

* the dictionary marks no syllabic nasals and liquids and writes n before a velar (nk, ng, nq);
* h and ɦ vary by speaker;
* the long vowel of iin- een- is written once, without a length mark.
"""
import re


def collapse(s):
    s = s.replace("\u0329", "")
    s = re.sub("[ŋɲɳ](?=[kɡxǃǀǁdtʈɖŋ])", "n", s)
    s = s.replace("ɦ", "h").replace("ː", "")
    return s
