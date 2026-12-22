"""Sorani. The Wiktionary gold mixes transcribers: a / æ / ɛ for ە, ɑː for ا, ɪ for the short i, c ɟ for k ɡ before
front vowels (an allophone most do not write), ŋ for n before k g, i̯ u̯ for j w after a vowel, u for the short و.
The AsoSoft gold (tools' --gold) copies the letters: an undotted ر at the start of a word is ɾ there though Sorani has only
the trill at the start, and a doubled final یی is iːj."""
import re


def collapse(s):
    for x, y in (("æ", "a"), ("ɛ", "a"), ("ɑː", "aː"), ("ɪ", "ə"), ("c", "k"), ("ɟ", "ɡ"), ("ŋ", "n"), ("ɔː", "oː")):
        s = s.replace(x, y)
    s = re.sub("(?<=[aeo])(ː?)[uʊ](?!ː)", r"\1w", s)
    s = re.sub("(?<=[aeo])(ː?)i(?!ː)", r"\1j", s)
    s = re.sub("(?<=iː)[uʊ](?!ː)", "w", s)
    s = re.sub("u(?!ː)", "ʊ", s)
    return re.sub("iːj$", "iː", re.sub("^ɾ", "r", s))
