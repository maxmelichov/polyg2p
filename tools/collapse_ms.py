"""Malay: the Indonesian collapse (tools/collapse_id.py) plus the final `a`/`ə` of Johor-Riau Malay,
which the gold lists as a variant (`ada` a d a / a d ə) and espeak writes `ə`."""
import collapse_id


def collapse(s):
    s = collapse_id.collapse(s)
    return s[:-1] + "ə" if s.endswith("a") else s
