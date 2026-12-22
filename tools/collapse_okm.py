"""Middle Korean (`okm`): what the headwords of the gold do not write, and its narrow entries.

* Tone: the gold has it for many words, the headwords have no side dots (they are read when a text has them).
* The phonetic entries write the voicing of k t p ts between voiced sounds, unreleased final stops, the tap and the
  palatal allophones before i; the rule file and the phonemic entries do not.
"""
PAIRS = [(t, "") for t in "\u0300\u0301\u0302\u030c\u031a"] + [("dʑ", "ts"), ("tɕ", "ts"), ("ɕ", "s"), ("ʑ", "z"), ("dz", "ts"), ("ɾ", "l"), ("ɦ", "ɣ"), ("b", "p"), ("d", "t"), ("ɡ", "k")]
