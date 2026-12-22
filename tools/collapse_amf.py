"""Hamer, for eval_rules.py. Gold: Wiktionary, part of it narrow.

* the narrow rows mark predictable detail: [β] of b and [ɾ] of r between vowels, [pʰ kʰ qʰ], voiceless and breathy final vowels;
* a long consonant is written double, the falling tone of a last vowel as a high tone;
* q is written q or qʼ, n before ɡ k both n and ŋ.
"""
import re


def collapse(s):
    s = re.sub("[\u0324\u0325\u0330\u031aʰ]", "", s).replace("β", "b").replace("ɾ", "r").replace("qʼ", "q")
    s = re.sub("ŋ(?=[kɡ])", "n", s).replace("\u0302", "\u0301").replace("˥˩", "˥")
    return re.sub("(tʃ|dʒ|[^\\W\\d_])\\1", r"\1ː", s)
