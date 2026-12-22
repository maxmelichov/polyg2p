"""Namuyi: details in which the entries of the word list differ among themselves for the same spelling."""
import re, unicodedata


def collapse(s):
    s = unicodedata.normalize("NFD", s)
    # a and ɑ are one phoneme (Pavlík: "can move back" beside a velar or uvular); the list writes ka and kɑ, qa and qɑ
    s = s.replace("ɑ", "a")
    # pitch of the same accent: falling ˥˧ ˥˨ ˦˨, low ˨ ˩˧, long low ˧˩ ˨˨˦ (three descriptions, see the entry guidelines)
    s = re.sub("˥˨|˦˨", "˥˧", s)
    s = re.sub("˨˨˦|˨˦", "˧˩", s)
    # the glide of uo ua: w or u̯
    return s.replace("uo", "wo").replace("ː", "")
