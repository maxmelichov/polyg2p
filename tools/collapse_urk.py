"""Differences between the transcribers of the Urak Lawoi' list (tools/eval_rules.py)."""
import re


def collapse(s):
    # last c and s: the sounds, jʔ and jh (h after front vowels), or the phonemes, c and s, for the same letters
    s = re.sub("jʔ$|c$", "c", s)
    s = re.sub("jh$|s$", "s", s)
    # one central vowel, written ə or ɨ
    s = s.replace("ɨ", "ə")
    # the glottal stop before a first vowel, left out in a few entries
    return s[1:] if s.startswith("ʔ") else s
