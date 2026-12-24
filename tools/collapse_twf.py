"""Northern Tiwa: the list writes tones as accents on the vowels; it writes the tone of a vowel group on one or on both vowels."""
import re

V = "æeɤiuɑɛ"


def collapse(s):
    s = s.replace("ʼ", "ʔ").replace("ʰ", "h").replace("ʷ", "w")  # notation: stop + ʔ, stop + h, stop + w in the list
    # one tone for a group of vowels, after its last vowel
    return re.sub(rf"([{V}]\u0303?)([˥˧˩]+)([{V}]\u0303?)(?:\2)?", r"\1\3\2", s)
