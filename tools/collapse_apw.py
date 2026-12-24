"""Western Apache: the gold mixes several narrow transcriptions (tones as accents, as pitch numbers, or absent)."""
import re


def collapse(s):
    s = re.sub("[\u0300\u0301\u0302\u0304\u030c˥˦˧˨˩]", "", s)  # tones: no two sources agree; ours follow the spelling
    for a, b in [("d", "t"), ("b", "p"), ("ɡ", "k"), ("a", "ɑ"), ("ɪ", "i"), ("ɛ", "e"), ("ʊ", "u"),
                 ("ɔ", "o"), ("nː", "n"), ("tz", "ts"),
                 ("tʰʔ", "tʼ"), ("pʰʔ", "pʼ"), ("tʰsʔ", "tsʼ"), ("tsʔ", "tsʼ"), ("sʔ", "sʼ"), ("tʰɬʔ", "tɬʼ"),
                 ("tɬʔ", "tɬʼ")]:
        s = s.replace(a, b)                       # plain stops as voiced; exact vowel quality; ejectives written t + ʔ
    s = re.sub("tʰ(s|ʃ|ɬ)(?!ʼ)", r"t\1ʰ", s)  # the breath written before or after the second part of an affricate
    return re.sub("^ʔ", "", s)                    # automatic before a first vowel
