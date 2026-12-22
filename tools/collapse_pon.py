"""Differences between the transcribers of the Pohnpeian entries (tools/eval_rules.py)."""
PAIRS = [
    # s: sʲ in the description, s in part of the entries
    ("sʲ", "s"),
    # n before pw: mʷ in the description, m in the entries
    ("mʷpʷ", "mpʷ"),
    # the mark of the laminal t is written before or over the wrong letter in some entries
    ("t̻", "t"), ("o̻", "o"), ("n̻", "n"), ("ɐ̻", "ɐ"), ("̻", ""),
]
