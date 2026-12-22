"""Notation of the North Frisian gold (WikiPron frr_latn_narrow, Wiktionary frr): narrow transcriptions."""
import re

PAIRS = [
    ("ʰ", ""),  # aspiration, marked at the end of some words and not of others
    ("b̥", "b"), ("d̥", "d"), ("ɡ̊", "ɡ"), ("ɡ̥", "ɡ"),  # lax stops of Sylt
    ("ɾ", "r"), ("ʁ", "r"),
    ("ʊɐ", "uɐ"), ("ɪɐ", "iɐ"),  # the first part of ua and ia
    ("nj", "nʲ"),
]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # syllabic nasals and l: [vn̩ ɡŋ̍ pl̩] or [vən ɡən pəl]
    s = re.sub(r"(?<=[ɡkx])ŋ̩?$", "ən", s)
    s = re.sub(r"(?<=[bdfɡkmpstvzçxɐ])([nlm])̩", r"ə\1", s)
    return re.sub(r"(?<=[ɡkx])ŋ(?=[tˈˌ])", "ən", s)
