"""Pashto. The Wiktionary gold mixes dialects and habits of notation; the fold takes away what the spelling cannot decide:
the dialect of ښ (ʂ ç ʃ x), ږ (ʐ ʝ ɡ) and of څ ځ (t͡s s, d͡z z): x for ʂ ç, ɡ for ʐ ʝ, s for t͡s, z for d͡z on both sides (each is one letter, so
no reading error is hidden); ɪ ʊ for i u, ä a̠ ɐ for a, ɒ for ɑ, length, dental and stress marks, ɻ for ɽ, ɾ for r, ŋ for n, glides
written as vowels (a ɪ for aj), the ʔ that Pashto does not say, v ʋ for w, double consonants (Pashto has none, Elfenbein 1997)."""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[\u0300-\u036fːˑˈˌʰʷ.| ]", "", s)
    for a, b in (("ʦ", "s"), ("ʣ", "z"), ("ʧ", "tʃ"), ("ʤ", "dʒ"), ("ts", "s"), ("dz", "z"), ("ʂ", "x"), ("ç", "x"), ("ʐ", "ɡ"), ("ʝ", "ɡ"), ("g", "ɡ"), ("ɪ", "i"), ("ʊ", "u"), ("ɐ", "a"), ("ɒ", "ɑ"),
                 ("ɻ", "ɽ"), ("ɺ", "ɽ"), ("˞", ""), ("ɾ", "r"), ("ŋ", "n"), ("ʔ", ""), ("v", "w"), ("ʋ", "w"), ("ʌ", "a"), ("ɛ", "e"), ("ɔ", "o")):
        s = s.replace(a, b)
    s = re.sub("(?<=[aɑəoeu])i", "j", s)
    s = re.sub("(?<=[aɑə])u", "w", s)
    return re.sub(r"([^aɑəeiou])\1", r"\1", s)
