"""Broad-phone collapse for Afrikaans (used by eval_acc.py).

WikiPron writes diphthongs with glide marks (ʊə̯ ɪə̯ œʏ̯ ɛi̯), χ for g, ɦ for h, ɑ/a and ɛ/æ. espeak writes ɐ for short a,
æ for short e, h for h, øy for ui. All of that is folded to one inventory; vowel length and stress are dropped.
"""
import unicodedata

PAIRS = [("χ", "x"), ("ɣ", "x"), ("ɦ", "h"), ("ɑ", "a"), ("ɐ", "a"), ("ä", "a"), ("æ", "ɛ"), ("e", "ɛ"), ("ʌ", "ə"), ("ɨ", "ə"),
         ("ʏ", "y"), ("œʏ", "œy"), ("øy", "œy"), ("ɵ", "œ"), ("o", "ɔ"), ("ʊə", "oə"), ("ʊ", "o"), ("ɪə", "iə"), ("ɪ", "i"),
         ("ɾ", "r"), ("ʋ", "v"), ("ɫ", "l"), ("ɲ", "n"), ("ŋ", "ŋ"), ("ː", ""), ("ˑ", ""), ("ʒ", "dʒ"), ("ʤ", "dʒ"), ("ʧ", "tʃ"),
         ("ɛi", "əi"), ("ɛɪ", "əi"), ("əɪ", "əi"), ("ɔu", "œu"), ("əu", "œu"), ("əʊ", "œu"), ("ɔʊ", "œu"), ("œʊ", "œu"), ("ʊɪ", "oəi"),
         ("ɔɪ", "oəi"), ("c", "tʃ"), ("ɡ", "g")]


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = s.replace("̃", "")
    s = "".join(ch for ch in s if not unicodedata.combining(ch))
    s = unicodedata.normalize("NFC", s)
    for a, b in PAIRS:
        s = s.replace(a, b)
    s = s.replace("œy", "œi").replace("ɑi", "ai")
    out = []
    for ch in s:
        if out and out[-1] == ch and ch not in "aeiouəœy":
            continue
        out.append(ch)
    return "".join(out)
