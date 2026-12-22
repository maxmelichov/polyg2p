"""Venda, for eval_rules.py. Gold: the NCHLT-inlang dictionary (rules checked by practitioners, broad phone set).

* the dictionary marks no syllabic nasals and liquids and writes n before a velar (nk, ng, nq);
* the dental and the alveolar d are kept apart as d and dʒ, dzh is dzɦ and pf pʼf: labels, not sounds; ts and
  the rest agree. d, dʒ and dzɦ are folded, so a confusion among these three does not count;
* a doubled m of the prefix is written once, ṅw as nw.
"""
import re


def collapse(s):
    s = s.replace("\u0329", "")
    s = re.sub("[ŋɲɳ](?=[kɡxǃǀǁdtʈɖŋ])", "n", s)
    s = s.replace("dzɦ", "dʒ").replace("dʒ", "d").replace("pʼf", "pf").replace("mm", "m").replace("ŋw", "nw")
    s = s.replace("ŋn", "nn").replace("dʲ", "ɟ")
    return s
