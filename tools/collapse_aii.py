"""Differences between the transcribers of the Assyrian gold (Wiktionary editors), folded in the `lang` score."""
import re

V = "aeiouɑəɪæʌ"
PAIRS = [
    ("ɑ", "a"),  # zqapha is written ɑː or aː by different editors; length keeps it apart from pthaha
    ("æ", "a"),
    ("ʌ", "a"),
    ("ə", ""),  # the schwa of a cluster is written by some editors, "(ə)" or left out by others
    ("rˤ", "r"),  # the colour of r is written in a few entries only
    ("ɾ", "r"),
    ("y", "j"),  # the letter y in the American way (ʔay.daː); the language has no front rounded vowel
]


def collapse(s):
    # ɑ is the quality of zqapha, a long vowel by itself; some editors leave its length out or write it on the consonant
    # behind it (θɑjːtɑː for θɑːjtɑː)
    # and a last a is zqapha too, since pthaha does not end a word; the diphthong aw is also written ɑw
    s = re.sub("ɑw(?![aeiouɑɪə])", "aw", s)
    s = re.sub("a$", "aː", re.sub("ɑː?", "ɑː", s))
    # a consonant can only be long between vowels: before another one or at the end the same syllable is written
    # with one or two (məzabbnɑːnɑː, məzabnɑːnɑː). A schwa is a vowel here, so this comes before the schwa is taken out: ʔakkəθɑː is not ʔakθɑː
    s = re.sub(f"([^{V}ː]ˤ?)\\1(?![{V}ː])", r"\1", s)
    s = re.sub(f"(?<=[^{V}])ː(?![{V}])", "", s)
    for x, y in PAIRS:
        s = s.replace(x, y)
    # the vowel table of the language has one e, one i, one o and one u: their length says nothing (paːleʃ, paːleːʃ)
    return re.sub("(?<=[eiou])ː", "", s)
