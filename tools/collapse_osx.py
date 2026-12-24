"""Notation of the Old Saxon gold (WikiPron osx_latn_broad, Wiktionary osx)."""
import re

PAIRS = [
    ("s̠", "s"), ("s̻", "s"),
    ("ɑ", "a"),
    ("β", "f"), ("v", "f"),  # ƀ between vowels is listed as [f], [v] or [β]
    ("ʊ", "u"), ("ɪ", "i"), ("y", "u"), ("ɔ", "o"),
    ("ɡ", "ɣ"),  # g as [ɣ] or [ɡ]
    ("ɛ", "e"),  # short e: [e] and [ɛ] without a system
    ("io", "ia"),  # io is [iɔ̯] or [iɑ̯], both listed for the same words
    ("ŋ", "n"),
    # the voiced f th s inside a word and the voiceless final g of the grammars (Holthausen § 51 to 62): the gold writes one sign
    # for each sound of the system, [θ s] in ertha, lithan, driosan, and both [ɣ] and [x] for the last letter of almahtig
    ("ð", "θ"), ("z", "s"),
]


def collapse(s):
    for a, b in PAIRS:
        s = s.replace(a, b)
    return re.sub("x$", "ɣ", s)  # only there: inside a word [x] is h and [ɣ] is g
