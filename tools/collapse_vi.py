"""Broad-phone collapse for Vietnamese, Northern (used by eval_acc.py).

Gold is WikiPron's Hanoi narrow file: spaced phones, tone letters at the end of each syllable, a
glottal stop before every vowel-initial syllable, and the Hanoi allophony (labialised finals `w ŋ͡m`
`w k͡p`, palatal glides before `ch nh`) that espeak and polyg2p do not write. collapse_raw runs
before eval_acc's common stripping and:

* turns the gold tone letters into the digits espeak writes (ngang 7 [1 in ours inside a clause: folded], huyền 2, sắc ɜ, hỏi 4, ngã 5,
  nặng 6), then moves every tone to the end of the word in order, so only the tone sequence is
  compared, not where in the syllable it is written;
* rewrites the gold allophony to the espeak spelling (`ə w ŋ͡m` -> `o ŋ`, `a j ŋ̟` -> `e- ɲ`);
* folds c / k, t̪ (written `t`) against th (written `t` in espeak, `tʰ` in the gold), ɓ b, ɨ y, ɕ ʃ.
"""
import re
import unicodedata

TONES = [("˦ˀ˥", "5"), ("˧ˀ˥", "5"), ("˧˨", "6"), ("˨ˀ˩", "6"), ("˧˩", "4"), ("˧˦", "ɜ"), ("˦˥", "ɜ"), ("˧˧", "7"), ("˨˩", "2"), ("˩˨", "6")]
ALLO = [("ə w ŋ͡m", "o ŋ"), ("a w ŋ͡m", "ɔ ŋ"), ("ʊ w ŋ͡m", "u ŋ"), ("ə w k͡p̚", "o k"), ("a w k͡p̚", "ɔ k"), ("ʊ w k͡p̚", "u k"),
        ("a j ŋ̟", "e- ɲ"), ("a j k̟̚", "e- c"), ("ə j ŋ̟", "e ɲ"), ("ə j k̟̚", "e c"), ("ï ŋ", "i ɲ"), ("ï k̟̚", "i c"),
        ("ï ", "i ")]


def collapse_raw(s):
    s = unicodedata.normalize("NFC", s.strip())
    ours = "ˈ" in s or "ˌ" in s
    if not ours:
        for a, b in TONES:
            s = s.replace(a, " " + b + " ")
        s = s.replace("ʔ", " ")
        s = re.sub(" +", " ", s.replace("͡", "͡"))
        s = " " + s.strip() + " "
        for a, b in ALLO:
            s = s.replace(" " + a + " ", " " + b + " ")
        s = s.replace(" tʰ ", " § ").replace(" t̚ ", " T ").replace(" t ", " T ").replace(" § ", " t ")
        s = s.replace(" ŋ̟ ", " ɲ ").replace("ŋ͡m", "ŋ").replace("k͡p̚", "k")
        s = s.replace("t͡ɕ", "tʃ")
        s = s.replace(" ", "")
    else:
        s = s.replace("t̪", "T").replace("ɪ", "j").replace("iɛ", "iə").replace("ɕ", "ʃ").replace("e-", "e-")
        s = s.replace(" ", "")
    s = s.replace("ˈ", "").replace("ˌ", "")
    for m in ("̚", "̟", "̠", "̪", "̥", "̞", "̩", "̯", "̃", "̹", "̈"):
        s = s.replace(m, "")
    # espeak writes the level tone 1 inside a clause and 7 on its last stressed syllable; the gold's ngang is one tone
    s = s.replace("1", "7")
    tones = "".join(re.findall("[2-7ɜ]", s))
    s = re.sub("[2-7ɜ]", "", s)
    return s + "|" + tones


PAIRS = [("c", "k"), ("ɓ", "b"), ("ɨ", "y"), ("ï", "i"), ("ɹ", "z"), ("ʊ", "u"), ("ʒ", "z"), ("ɣ", "ɡ"), ("ː", "")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    return s
