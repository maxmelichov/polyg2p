"""The sounds that ASJP word lists keep apart (Brown, Holman, Wichmann, Velupillai 2008): seven vowels, no length, no tones, no nasal vowels as a class of their own, one
r, one kind of l, retroflex as dental, ʃ and all other hushing fricatives as one. Both sides of a comparison with such a list are cut down to them."""
import re
import unicodedata

VOWEL = {"i": "iɪyʏ", "e": "eø", "ɛ": "ɛæœ", "ə": "əɨʉɘɵɜɞɐʌɤ", "a": "aɑäɶ", "u": "uʊɯ", "o": "oɔɒ"}
CONS = {"p": "pɸ", "v": "vβʋ", "θ": "ð", "t": "tʈ", "d": "dɖɗ", "b": "bɓ", "s": "s", "z": "z", "ʃ": "ʃʂɕ", "ʒ": "ʒʐʑ", "n": "nɳ", "ɲ": "ɲ", "x": "xɣ", "χ": "χʁħʕ", "h": "hɦ",
        "r": "rɾɽɹɻʀ", "l": "lɫɬɮɭʟ", "q": "q", "ɡ": "ɡg", "j": "jʝ", "c": "cɟ"}
MAP = {ord(c): k for t in (VOWEL, CONS) for k, v in t.items() for c in v}


def fold(s):
    s = unicodedata.normalize("NFD", s)
    s = "".join(c for c in s if not unicodedata.combining(c) and c not in "ːˑ.ˈˌ˥˦˧˨˩ʰʱʷʲˠˤʼ’'`\"~*$ʔ7⁰¹²³⁴⁵-")
    s = s.translate(MAP).replace("ts", "ʦ").replace("dz", "ʦ").replace("tʃ", "ʧ").replace("dʒ", "ʤ")
    return re.sub(r"(.)\1", r"\1", s)
