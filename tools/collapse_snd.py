"""Sindhi. Notation and habits of the transcribers of Wiktionary, who also differ among themselves on one word:
ɾ for r, ɦ for h, t͡ɕ for t͡ʃ, ʂ for ʃ, ɑ for a, w and v for ʋ; length left off a i u e o (always long in Sindhi);
q for k (both are given for ق); the short vowel at the end of a word, written by some and not by others
for the same word (رات raːt, raːtɪ; خط xət, xətʊ), never shown by the letters."""
import re


def collapse(s):
    for a, b in (("ɾ", "r"), ("ɦ", "h"), ("ɕ", "ʃ"), ("ʑ", "ʒ"), ("ʂ", "ʃ"), ("ɑ", "a"), ("w", "ʋ"), ("v", "ʋ"), ("q", "k")):
        s = s.replace(a, b)
    s = re.sub("([aiueo])(\u0303?)ː?", r"\1\2ː", s)
    return re.sub("(?<=.[^əɪʊː])[əɪʊ]$|(?<=ː)[əɪʊ]$", "", s)
