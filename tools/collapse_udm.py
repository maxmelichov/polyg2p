"""Udmurt: notation only. The gold writes a long consonant as two letters when the stressed syllable starts inside it
(adʑˈdʑon) and as a long one elsewhere (adʑːɯˈton), and marks ӝ ӵ as apical (dʒ̺)."""
import re


def collapse(s):
    s = s.replace("̺", "").replace("-", "")
    s = re.sub(r"(tɕ|dʑ|tʃ|dʒ)\1", r"\1ː", s)
    return re.sub(r"([^\Waeiouɛɘɯʌ])\1", r"\1ː", s)
