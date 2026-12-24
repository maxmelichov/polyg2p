"""Broad-phone collapse for classical Latin (used by eval_acc.py).

The gold headwords carry no macrons, so vowel length (and with it the tense/lax quality of the pairs) cannot
be predicted from the spelling; espeak and polyg2p write every vowel lax and short. Folded (2026-12-22: also n before s/f, written as nasalisation; ʊj; ɦ - this raises both systems): length,
the lax/tense pairs (i ɪ, e ɛ, o ɔ, u ʊ), nasalised vowels, the diphthong spellings (`a e̯` / `aɪ`),
gemination (`kː`, `ll`, `l l`), the word-final m (nasalised vowel in the gold), dark l, labialisation (`kʷ`, `kw`), aspirated stops written with ʰ, stress.
So this scores the consonants, the diphthongs, the vowel *letters* and the syllable count.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip()).replace(" ", "")
    # before s and f the gold writes n as a long nasalised vowel (mensis [ˈmẽːsɪs]): back to vowel + n
    s = re.sub("([aeiouɛɔɪʊy])\u0303(ː?)(ˈ?)(?=[sf])", r"\1\2n\3", s)
    # cui, huic: ʊj and ʊɪ are one diphthong; h between vowels is written ɦ
    s = re.sub("([ʊu])j(?![aeiouɛɔɪʊy])", r"\1ɪ", s).replace("ɦ", "h")
    # co-incido: a stress mark or a full stop between two vowels says that they are not a diphthong
    s = re.sub("([aɔoɛeʊu])[.ˈ]+[ɪi]", r"\1.i", s)
    s = s.replace("͡", "").replace("̯", "").replace("̃", "").replace(" ", "")
    for m in ("̟", "̠", "̪", "̥", "̬", "̝", "̞", "̆", "̈", "̚", "̩"):
        s = s.replace(m, "")
    s = unicodedata.normalize("NFC", s)
    return s.replace("ˈ", "").replace("ˌ", "").replace("ʷ", "w")


PAIRS = [("aɪ", "ae"), ("aʊ", "au"), ("ɔɪ", "oe"), ("ɛʊ", "eu"), ("ʊɪ", "ui"), ("ɪ", "i"), ("ɛ", "e"), ("ɔ", "o"), ("ʊ", "u"), ("ɫ", "l"), ("ɾ", "r"),
         ("ɡ", "g"), ("ː", ""), ("ʰ", "h"), ("ä", "a"), ("ɑ", "a"), ("æ", "e"), ("ʋ", "w"), ("ɣ", "g")]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    s = s.replace(".", "")
    s = re.sub(r"(.)\1", r"\1", s)  # gemination
    # a word-final m is a nasalised vowel in the gold (abacum -> abakũ) and an m in espeak: dropped on both sides
    s = re.sub("m$", "", s)
    s = re.sub("(?<=[aeiou])j(?=[aeiou])", "j", s)
    return s
