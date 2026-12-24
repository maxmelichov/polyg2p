"""Bavarian, for eval_rules.py. Gold: WikiPron (English Wiktionary), several transcribers and towns (Vienna, Munich, Upper Palatinate).

* the lenes are voiceless, b d ɡ with or without the ring;
* one a-sound for a and à is written a or ɑ; å is written ɔ or ɒ, with or without the nasal of the next consonant (ɒ̃);
* the fortis stops are written as long lenes (b̥ː d̥ː ɡ̥ː) or as p t k; before and after s ʃ f x, and after ŋ, the two do not contrast;
* the second part of a diphthong is written i ɪ e ɛ or u ʊ o ɔ;
* short e covers two vowels, e and ɛ, which most towns merge in different ways (Boarische Umschrift page: a dialect tells apart only two of è e é); the first part
  of oa ea oi ou is open or closed by region (the table of that page gives both, oɐ ɔɐ, eɐ ɛɐ);
* w is one phoneme, written v ʋ β; r is r ʀ ʁ; x is x or χ;
* syllabic n after f, p, k, x is written n̩ ɱ̩ m̩ ŋ̩ ɴ̩; a long fricative after a short vowel is written fː sː or f s;
* k before a stressed vowel is kʰ or k; ü is ʏ or y, i is ɪ or i, u is ʊ or u.
"""
import re


def collapse(s):
    s = re.sub("[\u0325\u030a\u0303]", "", s).replace("ʰ", "").replace("ɑ", "a").replace("ɒ", "ɔ").replace("ɫ", "l")
    s = re.sub("([bdɡ])ː", lambda m: {"b": "p", "d": "t", "ɡ": "k"}[m[1]], s)
    s = re.sub("([ptkfsʃxçmnŋl])ː", r"\1", s)
    s = re.sub("[ʋβ]", "v", s)
    s = re.sub("[ʀʁ]", "r", s).replace("χ", "x")
    s = re.sub("[ɱɴ](\u0329?)", r"n\1", s)
    s = re.sub("(?<=[pfkxbɡs])[mŋ]\u0329?$", "n", s).replace("\u0329", "")
    s = s.replace("ɪ", "i").replace("ʏ", "y").replace("ʊ", "u")
    s = re.sub("(?<=[aɔoeɛuœ])[eɛ]", "i", s)
    s = re.sub("(?<=[aɔo])[oɔ]", "u", s)
    s = re.sub("[ptk](?=[sʃfptk])|(?<=[sʃfxçptkŋ])[ptk]", lambda m: {"p": "b", "t": "d", "k": "ɡ"}[m[0]], s)
    s = re.sub("ɔ(?=[ɐiu])", "o", s).replace("ɛ", "e")
    return s
