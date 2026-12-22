"""Broad-phone collapse for Mongolian, Khalkha (used by eval_acc.py).

The gold mixes two transcriptions: hand-written Ulaanbaatar entries after Svantesson et al. 2005 (short vowels after the
first syllable are ə and predictable, final ones not said, long ones written without a mark) and the output of a
Wiktionary template that spells every written vowel out. What the two share is scored: the consonants and the vowel of the
first syllable with its length. The vowels of the later syllables are dropped on both sides: the long ones are copied from
the spelling and the short ones follow one convention or the other.

Folded: lax/tense and front/back vowel pairs (ɔ, ʊ u, ɵ o, ɐ a ä ɑ), e/i (the Ulaanbaatar merger), ai/æː/ɛː, ɔi/œː,
aspiration, palatalisation, the glide spellings (i̯ u̯ w̜), ɢ/ɡ/k/ɣ, ɮ/l/ɬ, ɕ/ʃ, the affricates of one series, r variants, n/ŋ/ɴ.
Set POLYG2P_MN_STRICT=1 to keep every vowel (for the hand-written entries only, whose ə is systematic).
"""
import os
import re
import unicodedata

STRICT = os.environ.get("POLYG2P_MN_STRICT") == "1"


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip())
    s = s.replace("͡", "").replace("͜", "").replace("‿", "").replace(" ", "").replace(".", "")
    s = re.sub(r"[aɐɑ][̯̟̠̈]*[ie]̯?", "æː", s)
    for m in "̯̜̥̟̠̪̞̝̹̩̤̰͉̙̘̝̊̆̈̃̂̌̄́̀̚":
        s = s.replace(m, "")
    s = unicodedata.normalize("NFC", s)
    # plain o is the ө of the hand-written entries (о is ɔ)
    s = s.replace("o", "ɵ").replace("œː", "ɔj").replace("œˑ", "ɔj")
    for m in "ʲˈˌ˖˕()ʰ":
        s = s.replace(m, "")
    return s.replace("ˑ", "ː")


PAIRS = [("tɕ", "ʧ"), ("tʃ", "ʧ"), ("dʑ", "ʧ"), ("dʒ", "ʧ"), ("ts", "ʦ"), ("dz", "ʦ"), ("ɕ", "ʃ"),
         ("ɐ", "a"), ("ɑ", "a"), ("æ", "e"), ("ɛ", "e"), ("œ", "o"), ("ɞ", "o"), ("ɔ", "o"), ("ʊ", "u"), ("ɵ", "u"), ("ø", "u"), ("ɪ", "i"), ("ɘ", "ə"), ("ɨ", "i"), ("y", "u"),
         ("ɢ", "k"), ("ɡ", "k"), ("g", "k"), ("ɣ", "k"), ("ʁ", "k"), ("q", "k"), ("ɴ", "n"), ("ŋ", "n"), ("χ", "x"), ("ç", "x"), ("ɮ", "l"), ("ɬ", "l"), ("ɾ", "r"), ("d", "t"), ("b", "p"),
         ("w", "v"), ("β", "v"), ("ʋ", "v"), ("ʍ", "v"), ("ɸ", "v")]
V = "aeiouə"


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    s = s.replace("e", "i")
    # a glide after a vowel and not before one is the second half of a diphthong (uj = ui)
    s = re.sub(f"(?<=[{V}ː])j(?![{V}])", "i", s)
    m = re.search(f"[{V}]", s)
    if not m:
        return s
    head, rest = s[: m.end()], s[m.end():]
    if rest[:1] == "ː":
        head, rest = head + "ː", rest[1:]
    if STRICT:
        return head + rest.replace("ː", "")
    return head + re.sub(f"[{V}ː]", "", rest)
