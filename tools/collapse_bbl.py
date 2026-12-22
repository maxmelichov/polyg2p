"""Bats: small differences between the editors."""
import re


def collapse(s):
    for x, y in [("ʋ", "v"), ("ɾ", "r"),  # one phoneme each
                 ("ĕ", "e"), ("ĭ", "i"), ("ŏ", "o"), ("ŭ", "u"), ("ă", "a"),  # ultra-short vowels are marked in some entries only
                 ("ːʼ", "ʼː")]:  # order of the marks
        s = s.replace(x, y)
    return re.sub(r"(?<=[aeouãẽõũ])i(?!ː)", "j", s)  # diphthongs written with i̯ and with j
