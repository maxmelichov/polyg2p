"""Faroese: differences of notation in the gold."""


def collapse(s):
    # the second part of the long á: ɑ or a; r-sounds: ɹ ɻ ɾ r are written for the same sound
    s = s.replace("ɑ", "a")
    for a in "ɻɾr":
        s = s.replace(a, "ɹ")
    # the gold puts the voiceless ring of ŋ ɻ above the letter and broad() drops it; it is written by some transcribers only
    for a in "lnmŋɹɲ":
        s = s.replace(a + "̥", a)
    # b d g have no voice: a few entries write b d ɡ for p t k
    s = s.replace("b", "p").replace("d", "t").replace("ɡ", "k")
    # t n after r: retroflex or plain
    s = s.replace("ʈ", "t").replace("ɳ", "n")
    # hv: kʰv kv kf
    s = s.replace("kf", "kv").replace("kʰv", "kv")
    # tense or lax letter for the same vowel; long and short vowels differ by the length mark
    for a, b in (("i", "ɪ"), ("u", "ʊ"), ("e", "ɛ"), ("o", "ɔ")):
        s = s.replace(a, b)
    return s
