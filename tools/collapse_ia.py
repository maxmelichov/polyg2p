"""Free variants of Interlingua that the grammar leaves to the speaker (tools/eval_rules.py)."""
import re


def collapse(s):
    # c before e i and ti + vowel [ts] or [s]; s between vowels [s] or [z]; double consonants single or long; r ~ ɾ;
    # j [ʒ] or [dʒ]; i u before a vowel syllabic or a glide; h spoken or not
    s = s.replace("ts", "s").replace("dʒ", "ʒ").replace("ɾ", "r").replace("ɑ", "a").replace("ŋ", "n").replace("ː", "")
    s = re.sub(r"([^aeiou])\1", r"\1", s)
    s = re.sub(r"(?<=[aeiou])z(?=[aeiou])", "s", s)
    return s.replace("j", "i").replace("w", "u").replace("h", "")
