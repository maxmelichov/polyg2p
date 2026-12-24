"""Fold for Dongxiang: the nasal at the end of a syllable. The spelling has one letter n for [n] and [ŋ]; WikiPron writes both after the same vowels
(ghurun with ŋ, chasun with n; naran with ŋ, hulan with n), and Field (1997) reports that the nasal is often only a nasal vowel."""


def collapse(s):
    return s.replace("ŋ", "n")
