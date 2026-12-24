"""Jamaican Creole, for eval_rules.py. Gold: WikiPron (English Wiktionary), several transcribers.

* the short vowels: ɪ i, ʊ u, ɛ e are each one phoneme; the gold writes both letters, sometimes in one word (wɪkid);
* r is one phoneme, written r or ɹ; ou is one phoneme, written oʊ or ɔʊ;
* a and ɑ are one phoneme, short and long.
"""
PAIRS = [("ɪ", "i"), ("ʊ", "u"), ("ɛ", "e"), ("ɹ", "r"), ("ɑ", "a"), ("ɔu", "ou")]
