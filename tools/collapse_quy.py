"""Quechua: the gold writes the exact quality of the allophones; the rule file writes the plain letters."""
PAIRS = [
    ("ɪ", "i"), ("ʊ", "u"),              # /i u/ away from uvulars, [ɪ ʊ] with native speakers, [i u] with bilinguals
    ("ɛ", "e"), ("ɔ", "o"), ("ɑ", "a"),  # /i u a/ next to q
    ("e", "i"), ("o", "u"),              # part of the Ayacucho entries leaves the lowering next to q out; e, o are no phonemes
]
