"""Punjabi: map polyg2p / espeak / WikiPron (broad) output to one broad phone set.

Dropped: tone letters (kept as high / low with PA_TONE=class), the reduced final schwa (ə̆, ᵊ),
length, centring marks. Merged: ɑ/a/ä, ɪ/i, ʊ/u, ɦ/h, gemination (ː or doubled), the nasal mark on a
vowel right before a nasal consonant, the glide between i and a vowel; ʃ/ʒ is kept.
"""
import os
import re
import unicodedata

TONES = "˥˦˧˨˩"


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s)
    mode = os.environ.get("PA_TONE", "")  # "" tones dropped, "class" tone class after the vowel, "strict" as written
    s = s.replace(" ", "") if mode else s
    if not mode:
        for t in TONES:
            s = s.replace(t, "")
    s = s.replace("ə̆", "").replace("ᵊ", "").replace("ɪ̆", "ɪ").replace("ʊ̆", "ʊ")
    for a, b in [("ʱ", "H"), ("ʰ", "H"), ("̃", "N")]:
        s = s.replace(a, b)
    s = "".join(c for c in s if unicodedata.category(c) != "Mn")
    if mode == "class":
        s = _tone_class(s)
    return s


VOW = "aɑäəɪʊueioɛɔ"


def _tone_class(s):
    """Replace each tone run by L (starts low: ˩ ˨) or H, placed right after the nearest vowel before it."""
    out = []
    i = 0
    while i < len(s):
        if s[i] in TONES:
            j = i
            while j < len(s) and s[j] in TONES:
                j += 1
            cls = "L" if s[i] in "˩˨" else "H"
            k = len(out)
            while k > 0 and out[k - 1] not in VOW:
                k -= 1
            while k < len(out) and out[k] == "ː":
                k += 1
            if k == 0:
                k = len(out)
            out.insert(k, cls)
            i = j
        else:
            out.append(s[i])
            i += 1
    return "".join(out)


def collapse(s):
    for a, b in [("ɑ", "a"), ("ä", "a"), ("ɪ", "i"), ("ʊ", "u"), ("ɦ", "h"), ("ɾ", "r"), ("ɽ", "r"), ("dʒ", "dʒ"), ("ɛ", "e"), ("ɔ", "o"),
                 ("ɭ", "l"), ("ˑ", ""), ("ɖ", "d"), ("ʈ", "t"), ("ɳ", "n"), ("ŋ", "n"), ("ɲ", "n"), ("ʒ", "z"), ("ɡ", "g"), ("ʔ", ""), ("w", "ʋ")]:
        s = s.replace(a, b)
    s = s.replace("ː", "")
    s = re.sub(r"(.H?)\1", r"\1", s)
    s = re.sub(r"N(?=[nm])", "", s)  # a vowel before a nasal consonant is nasal by itself: ãːn = aːn
    s = re.sub(r"ij(?=[aeouə])", "i", s)  # the glide between i and a vowel
    return s
