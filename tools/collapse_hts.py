"""Folds for Hadza against the Wiktionary list: ɺ, ɾ and l are one sound in free variation (Wikipedia "Hadza language", note 5); the list writes the nasal
before a stop as n at every place (n k, n p) where the rules write ŋ k, m p; and it writes the voiceless palatal lateral of tl tlh dl in three ways
(𝼆, ʎ̥, ʎ), where the rules have ʎ̥ throughout."""
import re


def collapse(s):
    s = s.replace("ɺ", "ɾ").replace("l", "ɾ").replace("ŋk", "nk")
    s = s.replace("ʎ̥", "ʎ").replace("𝼆", "ʎ").replace("˔", "")
    return re.sub(r"m(?=p)", "n", s)
