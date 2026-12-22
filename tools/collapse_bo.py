"""Tibetan (Lhasa): differences between the transcriptions of the gold that the spelling does not decide."""
import re, unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s).replace("ȵ", "ɲ")
    # r has four realizations, ɹ ʐ ɾ r (Lhasa Tibetan, Wikipedia); at the end of a syllable it may be lost
    s = s.replace("ʐ", "ɹ")
    s = re.sub(r"(?<=ː)ɹ", "", s)
    # a final ག is kˀ, ˀ or only the falling tone, in the same entry
    s = re.sub(r"k?[ˀʔ](?=[˥˩]|$)", "", s)
    # ə is a in a closed or unaccented syllable
    s = s.replace("ə", "a")
    # the plain stops of the low register are written voiced or not (note to the consonant table there)
    for a, b in (("b", "p"), ("d", "t"), ("ɡ", "k"), ("ɟ", "c"), ("ɖ", "ʈ"), ("z", "s"), ("ʑ", "ɕ")):
        s = s.replace(a, b)
    return s
