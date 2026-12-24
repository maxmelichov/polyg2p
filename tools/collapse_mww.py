"""Folds for White Hmong: two ways to write one sound. The vowel of the letter o is ɔ in the sources of the rules and ɒ in the list (one phoneme,
nothing else in its place); the lateral release and the uvular prenasal are raised letters in the list; ˡʰ stands for ʰl."""


def collapse(s):
    for a, b in (("ɒ", "ɔ"), ("ˡʰ", "ʰl"), ("ˡ", "l"), ("ᶰ", "ɴ"), ("̊", "̥")):
        s = s.replace(a, b)
    return s
