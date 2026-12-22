"""Bulgarian: map polyg2p / espeak-ng / WikiPron (narrow) output to one broad phone set.

WikiPron does not mark stress, but it shows in the vowels: stressed `a ɤ ɔ u`, unstressed `ɐ ɐ o o`. polyg2p and
espeak-ng write `ə` for `ъ` and mark stress, so their vowels are first given the gold's quality: a word with the
wrong stress is then wrong here too, unless the vowels are `е и`. Merged: e/ɛ, dark/clear l, w/v, n/ŋ, m/ɱ, and the
centring and advancing marks. Kept: palatalisation (`ʲ`; `ɲ ʎ` are `nʲ lʲ`).
"""
import re
import unicodedata

VOW = "aɐəɤoɔuʊeɛiɪ"


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s).replace(" ", "").replace("ˌ", "")
    marked = "ˈ" in s
    s = "".join(c for c in s if not unicodedata.combining(c)).replace("͡", "")
    if marked or "ə" in s:
        out, stressed = [], False
        for c in s:
            if c == "ˈ":
                stressed = True
                continue
            if c in VOW:
                if stressed:
                    c = {"ə": "ɤ", "o": "ɔ", "ɐ": "a", "ʊ": "u"}.get(c, c)
                else:
                    c = {"ə": "ɐ", "a": "ɐ", "u": "o", "ʊ": "o", "ɔ": "o"}.get(c, c)
                stressed = False
            out.append(c)
        s = "".join(out)
    return s


def collapse(s):
    for a, b in [("ɛ", "e"), ("ɪ", "i"), ("ɫ", "l"), ("w", "v"), ("ŋ", "n"), ("ɱ", "m"), ("ɾ", "r"), ("ɲ", "nʲ"), ("ʎ", "lʲ"), ("ɕ", "ʃ"), ("ʑ", "ʒ"),
                 ("ʰ", ""), ("ː", "")]:
        s = s.replace(a, b)
    # l is written soft only by the gold before ю я ь; before е и both leave it
    return re.sub(r"(.)\1", r"\1", s)
