"""Broad-phone collapse for Xhosa (same fold as collapse_zu.py) (used by eval_acc.py).

WikiPron's Zulu/Xhosa entries carry tone (accents), vowel length (penultimate lengthening), breathy / voiceless /
creaky phonation diacritics, prenasalisation written as superscripts, and a click that is accompanied by a
velar (`k ǀ`, `ŋ ǀ`, `ɡ ǀʱ`). All of that is dropped; what is compared is the letter-level choice: which
click, aspirated or not, which lateral, ɓ vs b, the vowels, the nasal+stop sequences.
"""
import re
import unicodedata

CL = "ǀǃǁ"


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = "".join(ch for ch in s if not unicodedata.combining(ch))
    s = unicodedata.normalize("NFC", s)
    for a, b in [("ʱ", ""), ("ˀ", ""), ("ʷ", ""), ("ʼ", ""), ("ː", ""), ("ˈ", ""), ("ˌ", ""), ("ᶬ", "m"), ("ᵐ", "m"), ("ⁿ", "n"), ("ᵑ", "ŋ"),
                 ("ᶮ", "ɲ"), ("ᶢ", "ɡ"), ("ɠ", "k"), ("ɦ", "h"), ("ɛ", "e"), ("ɔ", "o"), ("ʒ", "dʒ"), ("ɟ", "dʒ"), ("ʤ", "dʒ"), ("ʧ", "tʃ"),
                 ("ŋ", "n"), ("ɱ", "m"), ("ʰʰ", "ʰ"), ("ə", "")]:
        s = s.replace(a, b)
    s = s.replace("ddʒ", "dʒ").replace("ɡ", "g")
    # the velar / nasal that accompanies a click is not a separate segment
    s = re.sub(rf"[kgn]+(?=[{CL}])", "", s)
    s = re.sub(r"dd", "d", s)
    # labialisation is a superscript w in the gold, a letter w after a consonant in ours
    s = re.sub(r"(?<=[^aeiou])w", "", s)
    return s
