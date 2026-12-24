"""Differences between the transcribers of the Javanese gold (tools/eval_rules.py)."""
import re


def collapse(s):
    # the final k: ʔ in the descriptions of the standard, written k by most of the entries and ʔ by the others
    s = re.sub("ʔ$", "k", s)
    # i, u, e of closed syllables: some entries write ɪ ʊ ɛ, others i u e, for the same kind of word (galuh, pantʊn)
    for a, b in (("ɪ", "i"), ("ʊ", "u"), ("ɛ", "e")):
        s = s.replace(a, b)
    # o before a syllable with i, u or a closed o: ɔ in the published descriptions (kɔri), written o or ɔ by the entries
    # (t͡ʃɔkɔt but bobɔt, kori)
    s = re.sub("o(?=[^aeiouəɔ]+(?:[iu]|ɔ[^aeiouəɔ]))", "ɔ", s)
    # n before c, j: written n by some entries (as in collapse_jv.py)
    return s.replace("ɲtʃ", "ntʃ").replace("ɲdʒ", "ndʒ")
