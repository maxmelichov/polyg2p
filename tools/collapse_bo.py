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
    # Notation: the list leaves the tone out in two of five second syllables that are high in the rest, of the same endings and nouns too
    # (པ མ བ ཆུ མཚོ with and without). The second syllable of a word has no low tone and only the falling one is marked against the level one, so
    # no tone and ˥˥ are the same there. A low or a falling tone still counts.
    m = re.match("[^˥˦˧˨˩]*[˥˦˧˨˩]+", s)
    if m:
        s = m[0] + re.sub("(?<![˥˦˧˨˩])˥˥(?![˥˦˧˨˩])", "", s[m.end():])
    return s
