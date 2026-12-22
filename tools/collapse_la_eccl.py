"""Church Latin: the gold is phonetic (stressed open vowels long, half-voiced s̬, assimilated n)."""
import re


def collapse(s):
    for a, b in [("̬", "\0"), ("s\0", "z"), ("n̠ʲ", "n"), ("nʲ", "n"), ("lʲ", "l"), ("l̠ʲ", "l"), ("ɱ", "n"),
                 ("kʷ", "kw"), ("ɡʷ", "ɡw"), ("sʷ", "sw")]:
        s = s.replace(a, b)
    s = re.sub(r"(?<=[aeiouɛɔ])ː", "", s)                      # length of a stressed open vowel
    s = re.sub(r"(ts|tʃ|dʒ|dz)ː", lambda m: m[1][0] + m[1], s)
    return re.sub(r"(.)ː", r"\1\1", s)
