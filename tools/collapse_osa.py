"""Osage: one gold in several notations."""
import re


def collapse(s):
    s = re.sub("\u0301", "", s)                    # high pitch: we write it as the stress mark, which is not compared
    for a, b in [("ʉ", "u"),                       # the phoneme /u/, said [ʉ ~ y] (Quintero)
                 ("ʰp", "pː"), ("ʰts", "tːs"), ("ʰtʃ", "tːʃ"), ("ʰt", "tː"), ("ʰk", "kː"), ("hk", "kː"),
                 ("pˣ", "px"), ("tˣ", "tx"), ("kˣ", "kx"), ("kʃʰ", "kʃ"), ("pʃʰ", "pʃ"), ("bʴ", "bɾ")]:
        s = s.replace(a, b)                       # fortis stops: long or preaspirated; clusters written small
    return s
