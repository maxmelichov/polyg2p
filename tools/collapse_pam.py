"""Differences the spelling cannot decide in the Kapampangan gold (tools/eval_rules.py)."""
import re


def collapse(s):
    # a is ə without stress and ɪ ʊ are the unstressed i u: with the stress unwritten, the entries themselves have both
    # for one word (tau tau ~ təu, api apiʔ ~ əpiʔ)
    s = s.replace("ə", "a").replace("ɪ", "i").replace("ʊ", "u")
    # the final glottal stop is a property of the word that the everyday spelling leaves out
    return re.sub("ʔ$", "", s)
