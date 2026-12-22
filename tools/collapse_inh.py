"""Ingush: as Chechen; the gold also writes оа as ɔɑ, аь as æ, ɛæ or ɛa, and kʲ ɡʲ where the spelling has only к г."""
import re


def collapse(s):
    # кх къ as affricates, х as velar or uvular: one phoneme each
    for x, y in [("ɛæ", "æ"), ("ɛa", "æ"), ("kʲ", "k"), ("kʼʲ", "kʼ"), ("ɡʲ", "ɡ"), ("ʋ", "v"), ("ɪ", "i"),
                 ("qxʼ", "qʼ"), ("qχʼ", "qʼ"), ("qx", "q"), ("qχ", "q"), ("χ", "x"),
                 ("ʡ", "ʕ"), ("ˤ", "ʕ"),  # ӏ, and the pharyngealised consonants (бӏ bˤ, bʕ)
                 ("ʰ", ""), ("ɾ", "r"), ("ɔ", "o"), ("ɛ", "e"), ("ɑ", "a"), ("ɐ", "a"), ("ə", "a")]:
        s = s.replace(x, y)
    # vowel length is not written and not agreed on
    s = re.sub("(?<=[aeiouyæø̃])ː", "", s)
    # second part of a falling diphthong: au, aw, av
    return re.sub("(?<=[aeouyæø])[wv](?![aeiouyæø])", "u", re.sub("(?<=[aeouyæø])j(?![aeiouyæø])", "i", s))
