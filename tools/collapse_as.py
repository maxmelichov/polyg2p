"""Assamese: differences between the Wiktionary transcribers that the spelling does not decide."""
import re


def collapse(s):
    # vowel harmony (ɔ -> o, ɛ -> e before a syllable with i or u) is regular in Assamese (en.wikipedia.org Assamese_language), but only
    # part of the entries write it: it is applied to both sides
    for _ in range(4):
        s = re.sub(r"ɔ(?=[^aeiouɔɛʊɪɒ][ʰʱ]?[iueo])", "o", s)
        s = re.sub(r"ɛ(?=[^aeiouɔɛʊɪɒ][ʰʱ]?[iueo])", "e", s)
    # a final h is written ɦ after ɔ and ʱ after the other vowels
    s = re.sub(r"(?<=[aeiouɔɛʊ̃])ʱ$", "ɦ", s)
    # the second part of a diphthong is written i or ɪ, u or ʊ, e or j
    s = re.sub(r"(?<=[aɔoɛe])(̃?)ɪ", r"\1i", s)
    s = re.sub(r"(?<=[aɔoɛe])(̃?)ʊ", r"\1u", s)
    s = s.replace("e\u0301", "j").replace("o\u0301", "o")  # (decomposed: broad() has taken the letters apart)
    # ɒ is another sign for the same vowel, ɾ for the same r
    return s.replace("ɒ", "ɔ").replace("ɾ", "ɹ")
