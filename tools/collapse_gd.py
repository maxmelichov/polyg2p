"""Scottish Gaelic: the gold mixes notations and dialects without labels; only differences of notation are folded."""
import re


def collapse(s):
    # nasal vowels are marked by some transcribers only
    s = re.sub("[̃]", "", s)
    s = s.replace("ã", "a").replace("ẽ", "e").replace("ĩ", "i").replace("õ", "o").replace("ũ", "u")
    # b d g have no voice in any dialect: b̥ d̥ ɡ̊ and p t k are the same sounds
    for a, b in (("b̥", "p"), ("d̥", "t"), ("ɡ̥", "k"), ("b", "p"), ("d", "t"), ("ɡ", "k"), ("ʒ", "ʃ")):
        s = s.replace(a, b)
    # slender d t: tʲ, d̥ʲ, tʃ, dʲʒ; ʲʰ or ʰʲ
    s = s.replace("ʰʲ", "ʲʰ").replace("tʲʃ", "tʲ").replace("tʃ", "tʲ").replace("tʲʲ", "tʲ").replace("tʲʰʃ", "tʲʰ")
    s = re.sub("c(?!\u0327)", "kʲ", s).replace("kʲʰʲ", "kʲʰ").replace("ŋʲ", "ŋ")
    # breath before p t k: a small or a full h
    s = re.sub("ʰ(?=[ptk])", "h", s)
    # broad l n r and dark l
    s = s.replace("ɫ", "lˠ").replace("ɾˠ", "rˠ").replace("ʌ", "ə").replace("ʝ", "j").replace("æ", "a").replace("ɑ", "a")
    # rt rd: a retroflex or plain s before the stop
    s = s.replace("rˠst", "rˠʃt")
    # r or ɾ for the plain tap; ɪ or i in unstressed syllables
    s = re.sub("r(?!ˠ)", "ɾ", s).replace("ɪ", "i")
    return s
