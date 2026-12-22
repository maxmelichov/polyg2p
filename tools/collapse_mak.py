"""Differences between the transcribers of the Makassarese gold (tools/eval_rules.py)."""
PAIRS = [
    # long consonants: tt or tː
    ("mː", "mm"), ("nː", "nn"), ("ŋː", "ŋŋ"), ("ɲː", "ɲɲ"), ("pː", "pp"), ("tː", "tt"), ("cː", "cc"), ("kː", "kk"),
    ("sː", "ss"), ("lː", "ll"), ("rː", "rr"),
    # n before c, ɟ: n or ɲ
    ("ɲc", "nc"), ("ɲɟ", "nɟ"),
]
