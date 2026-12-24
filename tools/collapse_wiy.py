"""Folds for Wiyot: the list writes the accented vowel with a high or falling tone mark (á, à); the rules write stress there, which is not
compared. The place of the accent is in the spelling, so only its tone is left out of the score."""


def collapse(s):
    return s.replace("\u0301", "").replace("\u0300", "")
