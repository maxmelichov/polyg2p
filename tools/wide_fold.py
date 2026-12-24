"""A fold for comparing two systems that write IPA by different conventions, the same for every language and for both sides.

Dropped: stress, length, tone, every diacritic and modifier letter (palatalisation, velarisation, aspiration, dentals, nasality, syllabicity,
glottalisation), double letters. Written as one: vowels that differ by one step of openness or by being lax (e ɛ, o ɔ, i ɪ, u ʊ, y ʏ, ø œ, a ɑ ɐ æ, ə and
the other central vowels), all r-sounds, all l-sounds but ʎ, retroflex and plain stops and nasals, hushing sounds, v ʋ w β, h ɦ, x χ ç, ɣ ʁ, i j, u w, palatal stops and
affricates. What is left says which sounds a system reads, not how it writes them; it is far too coarse to judge a system alone."""
import re
import unicodedata

LIG = {"ʦ": "ts", "ʣ": "dz", "ʧ": "tʃ", "ʤ": "dʒ", "ʨ": "tʃ", "ʥ": "dʒ", "ꭧ": "tʃ", "ꭦ": "dʒ"}
ONE = {"e": "ɛɜ", "o": "ɔɒ", "i": "ɪj", "u": "ʊwʉ", "y": "ʏɥ", "ø": "œɵɶ", "a": "ɑɐæʌ", "ə": "ɘɨɤɯɞᵻ", "r": "ɾɹɻɽʀɺ", "l": "ɫɭɬʟ", "t": "ʈ", "d": "ɖ", "n": "ɳŋɴɲ", "ʃ": "ʂɕ", "ʒ": "ʐʑʝ", "v": "ʋβⱱ", "h": "ɦħ",
       "x": "χç", "ɡ": "gɣʁɢ", "f": "ɸ", "s": "", "p": "", "k": "q", "m": "ɱ"}
MAP = {ord(c): k for k, v in ONE.items() for c in v}


def wide(s):
    s = unicodedata.normalize("NFD", "".join(LIG.get(c, c) for c in s))
    s = "".join(c for c in s if not unicodedata.combining(c) and unicodedata.category(c) not in ("Lm", "Sk") and c.isalpha())
    s = s.translate(MAP).replace("v", "u").replace("ʔ", "").replace("ʕ", "")
    for a, b in (("ts", "ʦ"), ("dz", "ʣ"), ("tʃ", "ʧ"), ("dʒ", "ʤ"), ("c", "ʧ"), ("ɟ", "ʤ")):
        s = s.replace(a, b)
    s = re.sub("t(?=[ʦʧ])|d(?=[ʣʤ])", "", s)  # a long affricate, tʧ or ʧʧ
    return re.sub(r"(.)\1+", r"\1", re.sub(r"(.)\1+", r"\1", s).replace("ʎ", "li"))
