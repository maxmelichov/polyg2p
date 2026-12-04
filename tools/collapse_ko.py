"""Broad-phone collapse for Korean (used by eval_acc.py).

Keeps what the orthography decides and espeak/polyg2p/WikiPron can agree on: the lenis / tense /
aspirated contrast of the stops, the vowel, the finals. Folds voicing of the lenis stops (an
allophone), unreleased marks, vowel length, the ㅐ/ㅔ merger, the glottal/palatal allophones of
ㅎ ㄴ ㄹ and the transcription variants of the glides.

collapse_raw runs before eval_acc's common stripping, which would throw ʰ and the tie bar away.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFC", s).replace("͡", "").replace(" ", "")
    s = unicodedata.normalize("NFD", s)
    for m in ("̚", "̹", "̠", "̞", "̟", "̝", "̜", "̪", "̥", "̬", "̩", "̯", "̈", "̃", "̊", "̤", "̰"):
        s = s.replace(m, "")
    s = unicodedata.normalize("NFC", s)
    s = s.replace("ˈ", "").replace("ˌ", "").replace(".", "").replace("-", "").replace("ː", "").replace("ˑ", "")
    # WikiPron writes the lenis ㅅ as sʰ / ɕʰ
    s = s.replace("cç", "kh").replace("kx", "kh")  # WikiPron: ㅋ before i
    s = s.replace("tɕh", "C").replace("tɕʰ", "C").replace("kh", "K").replace("kʰ", "K").replace("th", "T").replace("tʰ", "T")
    s = s.replace("ph", "P").replace("pʰ", "P")
    s = s.replace("sʰ", "s").replace("ɕʰ", "ɕ")
    # tense: the combining double-tilde-like mark U+0348 after the letter, or espeak's q / t- / p-
    s = re.sub("(tɕ|[kptsɕ])͈", lambda m: "ˀ" + m.group(1), s)
    s = s.replace("q", "k")
    return s


PAIRS = [("dʑ", "tɕ"), ("ɟ", "tɕ"), ("ʑ", "tɕ"), ("ɡ", "k"), ("g", "k"), ("d", "t"), ("b", "p"), ("ɸ", "h"), ("x", "h"), ("ʎ", "l"), ("ç", "h"), ("ʝ", "h"), ("c", "k"), ("β", "h"), ("ɣ", "k"),
         ("ɛ", "e"), ("æ", "e"), ("ɐ", "a"), ("a", "a"), ("ʌ", "ʌ"), ("ɔ", "o"), ("ɤ", "ʌ"), ("ə", "ʌ"), ("ɨ", "ɯ"), ("ɘ", "ʌ"), ("ɵ", "o"),
         ("ɥ", "w"), ("ɰ", "ɯ"), ("ɦ", "h"), ("ʃ", "ɕ"), ("ɲ", "n"), ("ɭ", "l"), ("ɫ", "l"), ("ɾ", "l"), ("ɹ", "l"), ("r", "l"),
         ("ʔ", "")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    # ㅢ: ɯj / ɯi / ɰi ; ㅟ wi / ɥi
    s = s.replace("ɯj", "ɯi")
    # a j-glide after the palatal affricates is not written by every source (져 tɕʌ / tɕjʌ)
    s = re.sub(r"(C|ˀtɕ|tɕ)j", r"\1", s)
    # palatalised n / l before a j-glide: ɲ ʎ in WikiPron, nj lj in espeak and polyg2p
    s = re.sub(r"([nlhK])j", r"\1", s)
    s = re.sub(r"(.)\1", r"\1\1", s)
    return s
