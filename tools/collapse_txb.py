"""Folds for Tocharian B against IE-CoR: ṣ and ly are written ʃ ʎ here and ʂ lʲ there, a final or preconsonantal ṃ is n here and a
nasal vowel there, the second part of a diphthong is a lax letter there, kw is one sound there; double affricates."""
import re


def collapse(s):
    s = re.sub(r"([aeiouəɨɪʊ])\u0303([ɪʊ]\u0303)?", lambda m: m[1] + (m[2] or "")[:1] + "n", s)
    return s.replace("ʂ", "ʃ").replace("ʎ", "lʲ").replace("ɪ", "i").replace("ʊ", "u").replace("kʷ", "kw").replace("tts", "ts")
