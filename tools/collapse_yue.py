"""Cantonese: map polyg2p, WikiPron (yue_hani_standard_broad) and espeak-ng `yue` output to one phone set (eval_acc.py).

Tones become the Jyutping digit at the end of the syllable (gold 55 35 33 21 13 22, checked syllables 5 3 2 -> 1 3 6).
espeak-ng's `yue` writes Jyutping letters with the tone digit after the vowel (3 as `ɜ`); they are read as Jyutping.
"""
import re
import unicodedata

DIGITS = str.maketrans("⁰¹²³⁴⁵⁶⁷⁸⁹⁻⁽⁾˥˦˧˨˩", "0123456789-()54321")
TONES = {"55": "1", "5": "1", "53": "1", "35": "2", "33": "3", "3": "3", "21": "4", "11": "4", "13": "5", "23": "5", "24": "5", "22": "6", "2": "6"}
ONSET = [("gw", "kʷ"), ("kw", "kʷʰ"), ("ng", "ŋ"), ("b", "p"), ("p", "pʰ"), ("d", "t"), ("t", "tʰ"), ("g", "k"), ("k", "kʰ"), ("z", "ts"), ("c", "tsʰ")]
RIME = [("aa", "aː"), ("oeng", "œːŋ"), ("oek", "œːk"), ("eoi", "ɵy"), ("eo", "ɵ"), ("oe", "œː"), ("yu", "yː"), ("ou", "ou"), ("ei", "ei"), ("ing", "ɪŋ"), ("ik", "ɪk"), ("ung", "ʊŋ"),
        ("uk", "ʊk"), ("a", "ɐ"), ("e", "ɛː"), ("i", "iː"), ("o", "ɔː"), ("u", "uː")]


def syllable(j):
    for a, b in ONSET:
        if j.startswith(a) and len(j) > len(a):
            o, r = b, j[len(a):]
            break
    else:
        m = re.match("[mfnlhwsj]?(?=.)", j)
        o, r = m.group(0), j[m.end():]
    if j in ("m", "ng"):
        return {"m": "m", "ng": "ŋ"}[j]
    for a, b in RIME:
        if r.startswith(a):
            r = b + (r[len(a):] if a not in ("oeng", "oek", "eoi", "ou", "ei", "ing", "ik", "ung", "uk") else r[len(a):])
            break
    return o + r.replace("ng", "ŋ")


def espeak(s):
    s = re.sub(r"\([a-z-]+\)", "", s).replace("ɡ", "g").replace("ɜ", "3")
    out = []
    # a syllable starts at a stress mark, a space, or where a coda cannot take the next consonant
    for w in re.split(r"[ ˈˌ]+", s):
        for m in re.finditer(r"([^0-9]+)([1-6])((?:ng|[mnptkiu])?(?![aeiouy]))", w):
            out.append(syllable(m.group(1) + m.group(3)) + m.group(2))
    return "".join(out)


def tone(m):
    t = re.sub(r"\(\d\)", "", m.group(0)).split("-")[-1]
    return TONES.get(t, "?")


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip())
    if re.search(r"[0-9]", s):
        s = espeak(s)
    else:
        s = re.sub(r"\d+(?:-\d+)*", tone, s.translate(DIGITS).replace(" ", ""))
    s = s.replace("͡", "").replace("ʰ", "H").replace("ʷ", "W")  # eval_acc strips these marks
    return "".join(c for c in s if unicodedata.category(c) != "Mn")


def collapse(s):
    return s.replace("ɡ", "k")
