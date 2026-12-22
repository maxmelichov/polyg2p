"""Nǀuu: the reference mixes several transcribers and phonetic detail that the spelling does not write."""
PAIRS = [
    # voiced clicks as one symbol; voiced sounds and final vowels heard as devoiced, on some copies of a word only
    ("ᶢ", "ɡ"), ("ɡ̥", "ɡ"), ("ɟ̊", "ɟ"), ("i̥", "i"),
    # the voiceless nasal of ǀʼ: the reference puts the ring above, where eval_rules.py drops it, the file below. So ǀʼ against nǀʼ is
    # not scored; the development part has no word with nǀʼ
    ("ŋ̥", "ŋ"),
    ("ʱ", "ʰ"),                       # breathy and voiceless aspiration
    ("ɦ", "h"),                       # initial h, written both ways for the same letter
    ("ʲ", ""),                        # palatal k before i e, in one variant of a word and not in the other
    # /a/ is one phoneme in Wikipedia's table; its quality varies between variants of the same word (ɑ ~ ə). No rule of the file
    # chooses between them
    ("ɑ", "ə"), ("a", "ə"),
    ("ɛ", "e"), ("ɪ", "i"), ("ʊ", "u"),  # open allophones of e i u, not in Wikipedia's five vowels
    ("ː", ""),
]
