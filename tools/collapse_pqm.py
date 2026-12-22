"""Maliseet-Passamaquoddy: one obstruent row, written voiceless in the broad gold, voiced in the narrow one."""
import re


def collapse(s):
    s = re.sub("[̀-̂˥˦˧˨˩ːˑ]", "", s)      # stress, pitch and phonetic length, which are not written
    for a, b in [("dʒ", "tʃ"), ("b", "p"), ("d", "t"), ("ɡ", "k"), ("z", "s"), ("ʰ", ""), ("æ", "e"), ("ɛ", "e"),
                 ("e̞", "e")]:                          # eh is an allophone of e
        s = s.replace(a, b)
    s = re.sub("^h(?=[ptks])", "", s)                 # the consonant that the initial apostrophe stands for
    return re.sub("h(?![aeiuə])", "", s)              # h before a consonant: a voiceless transition
