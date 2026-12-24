"""Broad-phone collapse for Kazakh (used by eval_acc.py).

The gold is small and narrow, with several variants per word (Wiktionary lists dialect and
speaker transcriptions): ɑ ɑ̝ ɐ a, æ ɛ, the reduced vowels ы і as ɯ ɤ ə ɘ ɪ ɨ, voicing and aspiration
of the stops (ɡ̊ d̥ tʰ qʰ), the palatalised and dark laterals, ʑ/ʒ/dʑ for ж, and the stress mark.
Also folded, as optional in the description of McCollum & Chen (JIPA 2021): the labial harmony of ы і е after a rounded
first syllable (мұсылман mʊsʊɫmɑn or mʊsəɫmɑn; the narrow entries write it, most broad ones do not), the onglide of an
initial о ө (от wot or ot), a long consonant written Cː or CC, a segment the gold puts in brackets, ŋ/n before a velar.
Marks of the narrow entries: o̙ is ұ (о is o̞), ɪ̯ ʊ̯ are the glides j w, ɛ is е (never ә in this list). Not folded: χ for қ, which
the list writes in half of the words with қ before a voiceless consonant and which would hide х.
All are folded; a word is right when it matches any variant.
"""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", re.sub(r"\([^)]*\)", "", s.strip()))
    s = re.sub("(?<!w )o[\u0300-\u036f]*\u0319[\u0300-\u036f]*", "ʊ", s)  # ұ of the narrow entries (w o̙ is о)
    s = re.sub("[ɪi]\u032f", "j", re.sub("[ʊu]\u032f", "w", s))
    s = s.replace("i\u032f\u0361e", "e").replace("i\u0361e", "e").replace("u\u0361w", "uw")
    for m in ("̝", "̞", "̘", "̙", "̟", "̠", "̥", "̬", "̯", "̆", "̈", "̃", "́", "̚", "̊", "̪", "ʲ", "ʷ", "͡", "ʰ", "ˀ", "̹", "̜", "̽", "̙", "(", ")", "."):
        s = s.replace(m, "")
    return unicodedata.normalize("NFC", s).replace(" ", "")


# one phoneme of the spelling each: β between vowels is б, ɴ ʟ are ң л next to қ ғ, ɥ is у next to a front vowel, ʂ ʐ are ш ж
PAIRS = [("β", "b"), ("ɴ", "ŋ"), ("ʟ", "l"), ("ɥ", "w"), ("ʂ", "ʃ"), ("ʐ", "ʒ"), ("ˠ", ""), ("ᶣ", ""), ("jj", "j"), ("ɑ", "a"), ("ɐ", "a"), ("ɛ", "e"), ("ɯ", "ə"), ("ɤ", "ə"), ("ɘ", "ə"), ("ɪ", "ə"), ("ɨ", "ə"), ("i", "ə"), ("ɵ", "ø"), ("ʉ", "u"), ("ʏ", "u"),
         ("ʊ", "u"), ("y", "u"), ("ɔ", "o"), ("œ", "ø"), ("ɡ", "k"), ("g", "k"), ("d", "t"), ("b", "p"), ("ɫ", "l"), ("ʁ", "ʀ"), ("ɣ", "ʀ"), ("ɢ", "ʀ"), ("ɾ", "r"),
         ("dʒ", "ʒ"), ("tʃ", "ʃ"), ("dʑ", "ʒ"), ("tɕ", "ʃ"), ("ʑ", "ʒ"), ("ɕ", "ʃ"), ("ʝ", "ʒ"), ("ː", ""), ("ˈ", ""), ("ˌ", ""), ("ʔ", ""), ("z", "s"), ("ʒ", "s"), ("ʃ", "s")]


V = "aæoøəɘɪeuyʏʉʊ"


def collapse(s):
    # the onglide of о ө, after a consonant too (kæsɪpwodɑq)
    s = re.sub("(?<![aɑɐæeɛəɪiɘɯɤoɔøuʊʉyʏ])[wyɥ](?=[ˈˌ]?[oøɵœ])", "", s)
    s = re.sub("(.)ː", r"\1\1", s)
    for a, b in PAIRS:
        s = s.replace(a, b)
    s = s.replace("χ", "x").replace("q", "k")
    s = re.sub("ŋ(?=[kʀ])", "n", s)
    s = re.sub("^je", "e", s)  # the onglide of an initial е
    # labial harmony after the first syllable
    m = re.search(f"[{V}]", s)
    if m:
        head, rest = s[: m.end()], s[m.end():]
        rest = rest.replace("ø", "e").replace("œ", "e")
        s = head + re.sub("u(?!w)", "ə", rest)
    # ij and i before a vowel, uw and w
    s = re.sub(f"əj(?![{V}])", "ə", s).replace("əj", "j").replace("əə", "ə")
    return re.sub("(?<=[^aæeoøəu])u?w", "uw", s)
