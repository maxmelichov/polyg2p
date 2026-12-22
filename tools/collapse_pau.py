"""Differences between the transcribers of the Palauan entries (tools/eval_rules.py)."""
PAIRS = [
    # one rhotic: the entries write r, the description ɾ (and r for rr)
    ("ɾ", "r"),
    # second parts of diphthongs: w, j in some entries, u, i in others (rou row, teu tɛu)
    ("w", "u"), ("j", "i"),
    # the short release vowel after a last consonant: some entries write it
    ("ᵊ", ""),
    # d: ð "in careful speech"; the phonemic entries write d, the voiceless variant is θ
    ("ð", "d"), ("θ", "d"),
]
