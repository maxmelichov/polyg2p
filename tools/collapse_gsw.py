"""Swiss German: notation of the gold (Wiktionary); several dialects and transcribers, mostly without labels."""
PAIRS = [
    # the weak stops and fricatives: with the voiceless ring or as plain letters (the ring under the letter is no other sound)
    ("b̥", "b"), ("d̥", "d"), ("ɡ̥", "ɡ"), ("v̥", "f"), ("z̥", "s"), ("ʁ̥", "x"), ("p̥", "p"),
    # ch: "vary between velar and uvular in all contexts" (Wikipedia "Zürich German")
    ("χ", "x"), ("ɣ", "x"),
    # one r: "traditional alveolar tap, uvular variants now more frequent"
    ("ʁ", "r"), ("ʀ", "r"), ("ɾ", "r"),
    # one a: [ɒ ~ ɑ] or [a] by region
    ("ɒ", "ɑ"), ("a", "ɑ"),
    ("v", "ʋ"),  # w is an approximant; written v by one transcriber
    # near-close vowels: a contrast "in the process of being lost" and not written by most
    ("ɪ", "i"), ("ʊ", "u"), ("ʏ", "y"),
    # strong consonants are the longer ones; the length mark is optional
    ("pː", "p"), ("tː", "t"), ("kː", "k"), ("fː", "f"), ("sː", "s"), ("xː", "x"), ("lː", "l"), ("mː", "m"), ("ɡː", "ɡ"),
    ("əl", "l"), ("l̩", "l"),  # syllabic l
]
