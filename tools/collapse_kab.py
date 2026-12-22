"""The Kabyle gold (Wiktionary) is phonemic: spirants are written as stops, and emphasis that the spelling hides is marked."""


def collapse(s):
    for x, y in (("β", "b"), ("ð", "d"), ("ʝ", "ɡ"), ("ç", "k"), ("c\u0327", "k"), ("θ", "t"), ("ɦ", "h"), ("ɣ", "ʁ")):
        s = s.replace(x, y)
    return s.replace("rˤ", "r")
