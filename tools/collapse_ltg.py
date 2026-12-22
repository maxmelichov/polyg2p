"""Differences the Latgalian spelling cannot decide (tools/eval_rules.py)."""


def collapse(s):
    # the two tones (falling, broken) are not written in the orthography and not in our output
    for c in "̀̂":
        s = s.replace(c, "")
    # allophone of n before k ɡ, written by us only; ʋ for v in one entry
    return s.replace("ŋ", "n").replace("ʋ", "v")
