"""Differences between the transcribers of the Fijian entries (tools/eval_rules.py)."""
PAIRS = [
    # prenasalised stops: written with a raised nasal by some entries, with a full nasal in the file
    ("ᵐ", "m"), ("ⁿ", "n"), ("ᵑ", "ŋ"), ("ᶯ", "ɳ"),
    # w between a and e: a few entries write ɰ
    ("ɰ", "w"),
    # ti, di: t͡ʃi, nd͡ʒi in the standard language (Wikipedia), written ti, ndi by the phonemic entries
    ("tʃi", "ti"), ("ndʒi", "ndi"),
]
