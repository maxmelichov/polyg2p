"""Transcriber differences in the Upper Sorbian gold (tools/eval_rules.py)."""
import re


def collapse(s):
    # soft consonants: one group of entries writes them as a phone (pʲ ɲ ɥ), the other as consonant + j
    for a, b in (("ɲ", "nʲ"), ("ɥ", "wʲ"), ("ʲ", "j")):
        s = s.replace(a, b)
    # before i and ě the softness is written by the same narrow entries only (běleny bʲɪlɛnɨ, běch bɪx)
    s = re.sub(r"(?<=[pbmwnʀ])j(?=[iɪ])", "", s)
    # the epenthetic j between a vowel and a soft consonant (myš mɨjʃ / mɨʃ) is written in a part of the entries only
    s = re.sub(r"([aɛɪiɨɔʊu])j(?=tʃ|dʒ|ʃ|ʒ|[pbmwnʀlf][ji])", r"\1", s)
    # h ~ ɦ and the velar nasal before k ɡ: notation of single entries
    return s.replace("h", "ɦ").replace("ŋ", "n")
