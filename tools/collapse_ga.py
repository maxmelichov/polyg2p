"""Irish: the gold mixes the three main dialects and several transcription habits, mostly without saying which.

Folded: how a dialect sounds one and the same phoneme. Not folded: which phoneme a dialect or an ending has.
"""
import re

PAIRS = []


def collapse(s):
    s = s.replace("̃", "")  # nasal vowels next to mh: written by some
    # a: ɑ a æ after broad and slender consonants (á: ɑː Connacht and Munster, aː Mayo, æː Ulster)
    s = s.replace("ɑ", "a").replace("æ", "a")
    # short vowels: narrow [ɨ e o ɞ ʌ u] or broad [ɪ ɛ ɔ ʊ] letters for the same vowel
    s = re.sub("[iɨ](?!ː)", "ɪ", s)
    s = re.sub("e(?!ː)", "ɛ", s)
    s = re.sub("o(?!ː)", "ɔ", s)
    s = re.sub("[uʌɞ](?!ː)", "ʊ", s)
    s = s.replace("ɔː", "oː").replace("ɯː", "iː")
    # broad bh mh: [w] in the north and west, [vˠ] in the south
    s = s.replace("vˠ", "w").replace("vʷ", "w")
    # diphthongs of abh and agh: au əu, ai əi
    s = s.replace("əʊ", "aʊ").replace("əɪ", "aɪ").replace("ɤɪ", "aɪ")
    return s
