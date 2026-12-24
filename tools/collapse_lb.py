"""Broad-phone collapse for Luxembourgish (used by eval_acc.py). Very generous, because the gold mixes the
conventions of its contributors: ë as `ə` or `e`, r as `r ʀ ʁ ɐ`, ch as `ç χ ɕ x`, diphthongs as `æ i̯` / `æɪ`,
dark vowels with length marks. Folded: ə/e/ɛ/æ?/ɐ (one reduced class), ɑ/a/ä, length, glide marks,
r variants, r in the coda (written r, ɐ, ɐ̯ or not at all after aː), the dorsal fricatives, ʊ/u, ɪ/i, voicing of final obstruents, ɜ/ə, stress.
Not folded: consonant identity otherwise, the diphthong vs vowel+glide count (written as two phones)."""
import re
import unicodedata


def collapse_raw(s):
    s = unicodedata.normalize("NFD", s.strip())
    s = s.replace("͡", "").replace(" ", "")
    for m in ("̯", "̪", "̠", "̟", "̝", "̞", "̥", "̊", "̈", "̃", "̹", "̜", "̩", "̚", "̬", "ˑ"):
        s = s.replace(m, "")
    s = unicodedata.normalize("NFC", s)
    return s.replace("ˈ", "").replace("ˌ", "")


PAIRS = [("ɑ", "a"), ("ä", "a"), ("ɛ", "e"), ("æ", "e"), ("ə", "e"), ("ɐ", "e"), ("ɜ", "e"), ("ʊ", "u"), ("ɪ", "i"), ("ɔ", "o"), ("ø", "e"),
         ("ʀ", "r"), ("ʁ", "r"), ("ɾ", "r"), ("ɹ", "r"), ("ç", "x"), ("χ", "x"), ("ɕ", "x"), ("ʑ", "x"), ("ʒ", "ʃ"), ("ː", ""), ("ɡ", "g"),
         ("b", "p"), ("d", "t"), ("g", "k")]


def collapse(s):
    # Gilles & Trouvain 2013 (in Wikipedia, "Luxembourgish phonology"): [ʑ] and [ʁ] are one phoneme /ʁ/ before a vowel, and the gold
    # writes both for the g of Spigel, Fligel, eegen; [w] is /v/ after k, ts, ʃ (Quell, zwee, schwaarz; Droit)
    s = re.sub("ʑ(?=ː?[aɑeɛæəɐɜiɪoɔuʊyøœ])", "ʁ", s)
    s = re.sub("(?<=[ksʃtp])w", "v", s)
    # -éieren is written with and without the schwa after the diphthong (eɪ̯ʀen, ɜɪ̯əʀən)
    s = re.sub("(?<=[eɛɜə][iɪ])[əeɐ](?=[ʀrʁ][əe]n?$)", "", s)
    for a, b in PAIRS:
        s = s.replace(a, b)
    s = re.sub(r"(.)\1", r"\1", s)
    # r in the coda: the gold writes Buer as uər uɐ uɐ̯, -er as ər ɐ, Aarm as aːrm aːm
    s = re.sub("(?<=a)r(?=[^aeiou]|$)", "", s)
    s = re.sub("(?<=[eiou])r(?=[^aeiou]|$)", "e", s)
    return re.sub(r"(.)\1", r"\1", s)
