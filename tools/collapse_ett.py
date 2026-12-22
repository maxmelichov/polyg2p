"""Etruscan (`ett`): the transcribers of the gold do not agree on a notation.

* 𐌂 is /k/ in half of the entries and the letter of the transliteration, c, in the others (𐌀𐌂𐌄 a.ke, 𐌀𐌊𐌀 a.ca).
* 𐌗 𐌙 are written χ (transliteration, or a fricative) or kʰ, 𐌈 θ or tʰ; the rule file has aspirated stops.
* 𐌅 is v or w, 𐌀 a or ɑ, the glide of diphthongs j or i̯.
"""
PAIRS = [("c", "k"), ("χ", "kʰ"), ("θ", "tʰ"), ("v", "w"), ("ɑ", "a"), ("j", "i")]
