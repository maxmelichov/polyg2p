"""Cherokee: the syllabary writes neither length, tone, h before a consonant nor aspiration; the gold does."""
import re


def collapse(s):
    s = re.sub("[̀-̂̄̋̌̏᷄-᷇ː]", "", s)  # tone accents and length
    s = s.replace("̃", "")                      # final vowels are nasal by rule; ə is nasal in the letter v anyway
    s = s.replace("ʰ", "").replace("̥", "")     # aspiration, voiceless sonorants
    for a, b in [("k", "ɡ"), ("t͡ɬ", "tɬ"), ("dɮ", "tɬ"), ("dl", "tɬ"), ("tl", "tɬ"), ("ɬ", "tɬ"), ("ttɬ", "tɬ"), ("ts", "dʒ"), ("tʃ", "dʒ"), ("dz", "dʒ"),
                 ("ɔ", "o"), ("ɑ", "a"), ("ɰ", "w")]:
        s = s.replace(a, b)                          # voicing is one series with two spellings; ts ~ dʒ by dialect
    s = re.sub("(?<!d)t(?![ɬ])", "d", s).replace("h", "")
    return s
