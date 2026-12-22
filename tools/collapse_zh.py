"""Mandarin: map polyg2p, WikiPron (cmn_hani_standard_broad) and espeak-ng `cmn` output to one phone set (eval_acc.py).

Tones become one digit per syllable at its end: 1 2 3 4, or 0 for a neutral tone (its contour is not compared). The gold
writes sandhi as `214-35`: the tone after the dash is spoken. Its falling tone before another one (`51-53`) is the fourth
tone. ZH_TONE=off drops tones. espeak-ng writes the first and the fourth tone both as `5` in its IPA, so its tones can
only be scored from its `-x` output (tools/eval_zh.py).
"""
import os
import re
import unicodedata

DIGITS = str.maketrans("⁰¹²³⁴⁵⁶⁷⁸⁹⁻⁽⁾˥˦˧˨˩", "0123456789-()54321")
# polyg2p `˥` alone is the first tone; a single lower letter is a neutral tone, as in the gold
TONES = {"55": "1", "5": "1", "35": "2", "214": "3", "21": "3", "51": "4", "53": "4", "1": "0", "2": "0", "3": "0", "4": "0"}


def tone(m):
    t = re.sub(r"\(\d\)", "", m.group(0)).split("-")[-1]
    return "" if os.environ.get("ZH_TONE") == "off" else TONES.get(t, "?")


def espeak(s):
    """espeak-ng's IPA: `ts.` retroflex, `o-` ɤ, `i.` / `i̪` the syllabic consonants, tone after the vowel, `h` aspiration."""
    s = re.sub(r"\([a-z-]+\)", "", s).replace("ˈ", "").replace("ˌ", "").replace("ɜ", "2")
    s = s.replace("ts.", "ʈʂ").replace("s.", "ʂ").replace("i.", "ɻ̩").replace("i̪", "ɹ̩").replace("o-", "ɤ")
    s = s.replace("nɡ", "ŋ").replace("χ", "x").replace("h", "ʰ").replace("æ", "ɛ")
    s = re.sub(r"\d", "", s) if os.environ.get("ZH_TONE") == "off" else s
    return re.sub("([yi])o", r"\1o", s)


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip())
    if re.search(r"[0-9]", s):
        s = espeak(s)
    else:
        s = s.translate(DIGITS).replace(" ", "")
        s = re.sub(r"\d+(?:\(\d\))?(?:-\d+(?:\(\d\))?)*", tone, s)
        # a particle on its own has no contour in the gold (`l ə`)
        s += "" if re.search(r"\d", s) or os.environ.get("ZH_TONE") == "off" else "0"
    s = s.replace("͡", "").replace("ˀ", "").replace("z̩", "ɹ̩").replace("ʐ̩", "ɻ̩")
    s = s.replace("̩", "ɿ").replace("ʰ", "H")  # eval_acc strips both marks
    return "".join(c for c in s if unicodedata.category(c) != "Mn")


# vowel quality that the environment decides, and the ways to write the glides
PAIRS = [("ɥ", "y"), ("j", "i"), ("w", "u"), ("ɪ", "i"), ("ʊ", "u"), ("ä", "a"), ("ɑ", "a"), ("ɤŋ", "əŋ"), ("əɻ", "ɤɻ"), ("ʐɻɿ", "ɻɿ"), ("ʐɿ", "ɻɿ")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # the gold writes the initial of a neutral syllable lenis (`d̥ə` for 的)
    for a, b in [("dz", "ts"), ("ɖʐ", "ʈʂ"), ("ɖ", "ʈʂ"), ("dʑ", "tɕ"), ("b", "p"), ("d", "t"), ("ɡ", "k")]:
        s = s.replace(a, b)
    s = re.sub("ə(?![nŋɻ])", "ɤ", s)
    s = re.sub(r"(?<=[pfm])uɔ|(?<=pH)uɔ", "ɔ", s).replace("uo", "uɔ")
    return re.sub(r"(?<![iuy])o(?!u)", "ɔ", s)
