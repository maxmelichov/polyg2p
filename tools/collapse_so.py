"""Somali, for eval_rules.py. The gold (Wiktionary) mixes phonemic and narrow transcriptions and marks what the spelling does
not show:

* the front and back sets of the vowels: ɑ æ are a, ɛ e, ɪ i, ɔ ɞ o, ʉ u;
* pitch accent: not in the spelling, not written;
* narrow detail: devoiced and spirantised b d g, aspirated and unreleased stops (ʔ͡p = b, ʔ͡t = d), ʡ͜ʢ = ʕ, ʜ = ħ, q͡ʡ = q,
  a lengthened final r, t͡ʃʰ for j (a regional reading of the same letter), a long vowel written twice.
"""
import re
import unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    s = re.sub("[̞̥̪̀́̂̄̃̊͜͡˥˧˩ʰˈˌ]", "", s)
    for a, b in [("ɑ", "a"), ("æ", "a"), ("ɛ", "e"), ("ɪ", "i"), ("ɔ", "o"), ("ɞ", "o"), ("ʉ", "u"), ("ʊ", "u"),
                 ("β", "b"), ("ð", "d"), ("ɣ", "ɡ"), ("ʡʢ", "ʕ"), ("ʢ", "ʕ"), ("qʡ", "q"), ("ʡ", "ʕ"), ("ʜ", "ħ"), ("ɾ", "r"),
                 ("tʃ", "dʒ"), ("ʔp", "b"), ("ʔt", "d"), ("ʔk", "ɡ"), ("ʔb", "b"), ("ɢ", "q"), ("x", "χ")]:
        s = s.replace(a, b)
    s = re.sub("(.)ː", r"\1\1", s)
    s = re.sub("rr$", "r", s)
    s = re.sub("(?<=[aeo])i(?![iaeou])", "j", s) if re.search("[aeo]i$|[aeo]i[^aeiou]", s) else s
    s = re.sub("(?<=a)u(?!u)", "w", s)
    s = re.sub("(?<=o)u(?!u)", "w", s)
    return re.sub("^ʔ", "", s)
