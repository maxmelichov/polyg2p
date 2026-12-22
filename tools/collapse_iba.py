"""Differences between the transcribers of the Iban gold (tools/eval_rules.py)."""


def collapse(s):
    for a, b in [
        # close vowels in a last closed syllable: ɪ ʊ in part of the entries
        ("ɪ", "i"), ("ʊ", "u"),
        # diphthongs: i, u or j, w as the second part
        ("aj", "ai"), ("aw", "au"), ("uj", "ui"), ("oj", "oi"),
        # the glide before a last ng, k, h: written iə uə əa ea aᵊ by some entries, left out by others in the same words' endings
        ("əa", "a"), ("ea", "a"), ("aᵊ", "a"), ("iə", "i"), ("uə", "u"),
        # n before tʃ, dʒ: n or ɲ
        ("ɲtʃ", "ntʃ"), ("ɲdʒ", "ndʒ"),
    ]:
        s = s.replace(a, b)
    # the glottal stop after a last vowel: a contrast that the spelling does not write (akaʔ, buta)
    return s[:-1] if s.endswith("ʔ") and s[-2:-1] in "aiu" else s
