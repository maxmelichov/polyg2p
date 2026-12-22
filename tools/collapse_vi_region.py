"""Broad-phone collapse for Vietnamese outside Hanoi: Saigon and Hue (used by eval_acc.py through collapse_vi-vn-x-*.py).

Gold is WikiPron's Saigon / Hue narrow file (tone letters end each syllable). Both sides become: tones as digits moved to the
end of the word in order, the falling glides of the high vowels dropped (`ɪ j` i, `ʊ w` u, `e j` e, `o w` o), the
doubly articulated finals ŋ͡m k͡p as ŋ k, tʰ against t, kʰ as x, both r sounds and both s sounds one letter each.
espeak's spellings of the same sounds (final `kh` for k, `ɔ-` for oj, no digit for ngang) are folded, so it is not charged
for notation.
"""
import re
import unicodedata

SOUTH = [("˨˩˨", "6"), ("˨˩˦", "4"), ("˦˥", "ɜ"), ("˧˧", "7"), ("˨˩", "2")]
CENTRAL = [("˨˩ ʔ", "6"), ("˦˧˥", "ɜ"), ("˨˩˦", "ɜ"), ("˧˨", "4"), ("˧˧", "7"), ("˦˩", "2")]


def raw(s, tones):
    s = unicodedata.normalize("NFC", s.strip())
    if "ˈ" in s or "ˌ" in s:
        s = re.sub("kh(?= |$)", "k", s).replace("ʊ", "w")
        s = re.sub("(?<=[^əeˈˌ ])([2-6ɜ]?)c(?= |$)", r"\1k", s)
        s = re.sub("(ə|ɔ)([2-6ɜ]?)-", lambda m: {"ɔ": "o"}.get(m[1], m[1]) + m[2] + "j", s)
        s = re.sub("[ˈˌ ]", "", s).replace("1", "7").replace("5", "4").replace("t̪", "T").replace("ɪ", "j").replace("iɛ", "iə").replace("e-", "a").replace("-", "")
        s = s.replace("ʝ", "j").replace("ɹ", "r").replace("ʐ", "r")
    else:
        for a, b in tones:
            s = s.replace(a, b)
        s = " " + s.replace("⁽ʷ ⁾", "w").replace("ʔ", "") + " "
        s = re.sub(" +", " ", s).replace("͡", "͡")
        for a, b in [(" ɪ j ", " i "), (" ʊ w ŋ͡m ", " u ŋ "), (" ʊ w k͡p̚ ", " u k "), (" ʊ w ", " u "), (" e j ", " e "), (" o w ", " o "), (" tʰ ", " t§ "),
                     (" t̚ ", " T "), (" t ", " T "), (" t§ ", " t "), ("ŋ͡m", "ŋ"), ("k͡p̚", "k"), ("k͡p", "k"), ("kʰ", "x"), ("t͡ɕ", "c"), ("ɹ", "r"), ("ʐ", "r"), ("ʂ", "s"), ("ʊ", "u")]:
            s = s.replace(a, b)
        s = s.replace(" ", "")
    s = "".join(c for c in unicodedata.normalize("NFD", s) if not unicodedata.combining(c))
    t = "".join(re.findall("[2-6ɜ]", s))  # ngang is the unmarked tone
    s = re.sub("[2-7ɜ]", "", s)
    return s + "|" + t


def collapse(s):
    for a, b in [("ɓ", "b"), ("ɨ", "y"), ("ː", ""), ("ɣ", "ɡ"), ("g", "ɡ")]:
        s = s.replace(a, b)
    return s
