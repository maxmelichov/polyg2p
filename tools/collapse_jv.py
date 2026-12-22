"""Differences between the notations of the Javanese gold (tools/eval_rules.py)."""
PAIRS = [
    # the lexicon of Google language-resources has one symbol for i/ɪ, u/ʊ and e/ɛ; the file writes the closed-syllable
    # allophones of the standard descriptions
    ("ɪ", "i"), ("ʊ", "u"), ("ɛ", "e"),
    # n before c, j: written n in the lexicon, ɲ in the descriptions
    ("ɲtʃ", "ntʃ"), ("ɲdʒ", "ndʒ"),
]
