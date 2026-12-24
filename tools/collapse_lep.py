"""Folds for Lepcha: the palatal stops of the reference (c cʰ), written tɕ tɕʰ here; /z/ is z ~ dz."""


def collapse(s):
    return s.split("~")[0].replace("tɕ", "c").replace("dz", "z")
