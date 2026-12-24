"""Norwegian Bokmål: map polyg2p / espeak-ng / WikiPron output to one broad phone set (used by eval_acc.py).

Kept: vowel quality and the length of stressed vowels where the gold writes it. Folded: the tone accents, consonant length,
doubled consonants, retroflexes (ʈ ɖ ɳ ɭ ʂ ɽ = r + consonant), r variants, a/ɑ, the reduced vowel against e/ɛ, v/ʋ, the sj and
kj spellings, ʏ/y, short u/ʊ, the glide or vowel second element of the diphthongs, final -ig with or without ɡ."""
import re
import unicodedata

PAIRS = [("¹", ""), ("²", ""), ("͡", ""), ("ˑ", ""), ("̩", ""), ("̯", ""), ("̂", ""), ("̌", ""), ("́", ""), ("̀", ""), ("ʰ", ""),
         ("ʉ̟", "ʉ"), ("ʏ", "y"), ("ə", "ɛ"), ("e", "ɛ"), ("a", "ɑ"), ("ɐ", "ɑ"), ("ɒ", "ɔ"), ("ɘ", "ɛ"),
         ("t͡ʃ", "tʃ"), ("ɕ", "ç"), ("sj", "ʃ"), ("ɧ", "ʃ"), ("ʒ", "ʃ"), ("ʂ", "ʃ"), ("ɾ", "r"), ("ɹ", "r"), ("ʁ", "r"), ("ʀ", "r"),
         ("ɽ", "l"), ("ʈ", "rt"), ("ɖ", "rd"), ("ɳ", "rn"), ("ɭ", "rl"), ("ʋ", "v"), ("w", "v"), ("ɫ", "l"), ("ŋɡ", "ŋ"), ("ŋn", "ŋn")]
VOW = "ɑɛæiɪoɔuʊʉyøœ"


def collapse(s):
    # the tone accents also on one code point (bûkːə, mòː)
    s = unicodedata.normalize("NFC", re.sub("[\u0300\u0301\u0302\u030c]", "", unicodedata.normalize("NFD", s)))
    # one r colours a whole cluster (først fœʂʈ is r + st)
    s = re.sub("([ʂʈɖɳɭ])([ʂʈɖɳɭ]+)", lambda m: m[1] + m[2].translate(str.maketrans("ʂʈɖɳɭ", "stdnl")), s)
    for a, b in PAIRS:
        s = s.replace(a, b)
    s = s.replace("rrt", "rt").replace("rrd", "rd").replace("rrn", "rn").replace("rrl", "rl").replace("rʃ", "ʃ").replace("rs", "ʃ")
    # short and long letters of one vowel: the length mark is what counts
    for a, b in (("i", "ɪ"), ("u", "ʊ"), ("o", "ɔ"), ("ø", "œ")):
        s = s.replace(a, b)
    s = re.sub("[ɛæ](?:ɪ|j)", "æɪ", s)
    s = re.sub("[ɑ](?:ɪ|j)", "ɑɪ", s)
    s = re.sub("[œɔ](?:y|j|ɪ)", "œy", s)
    s = re.sub("[æɛ](?:ʉ|v|ʊ)(?=[^" + VOW + "]|$)", "æʉ", s)
    s = re.sub(f"([^{VOW}])ː", r"\1", s)
    s = re.sub(f"([^{VOW}ː])\\1", r"\1", s)
    s = re.sub("ɪɡ$", "ɪ", s)
    # the glide after i (historie, India)
    s = re.sub("ɪː?j(?=[" + VOW + "])", "ɪ", s)
    # length: the gold lists write it on stressed vowels, some of them not at all
    return s.replace("ː", "")
