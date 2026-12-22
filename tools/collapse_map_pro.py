"""Proto-Austronesian (`map-pro`): the gold and Blust's table write the same sounds differently.

* *N is lʲ in the gold and ʎ in the table, *s ç and ʃ, *z ɟ͡ʝ and dʒ: palatals with two symbols each.
* *R is ʀ or r and *q is ʔ or q from entry to entry.
"""
# c + cedilla: the evaluator compares decomposed text
PAIRS = [("lʲ", "ʎ"), ("c\u0327", "ʃ"), ("ɟʝ", "dʒ"), ("ʀ", "r"), ("ʔ", "q")]
