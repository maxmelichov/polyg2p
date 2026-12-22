"""Differences between the transcribers of the Acehnese gold (tools/eval_rules.py)."""
PAIRS = [
    # second part of ai, ui, oi: i in the gold, j in the file
    ("aj", "ai"), ("uj", "ui"), ("oj", "oi"),
    # nasal + stop: written nᵈ, mᵇ (northern) or nd, mb
    ("ᵈ", "d"), ("ᵇ", "b"),
]
