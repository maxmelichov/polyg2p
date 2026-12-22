"""Aragonese: allophones and regional doublets that the gold lists for some words only."""
import re


def collapse(s):
    s = s.replace("j", "i").replace("w", "u")   # glides are also written i̯ u̯ (the evaluator drops the mark)
    return re.sub("ŋ", "n", s)                   # place of n
