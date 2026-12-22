"""Old Javanese (`kaw`): differences between the transcribers of the gold.

* Some entries lower u i to ʊ ɪ in closed syllables, as Modern Javanese does (luṅ lʊŋ), others do not (uṅu, sapuluh);
  the spelling and Zoetmulder's description have one u and one i.
* ḍ ṭ are retroflex in some entries and plain d t in most; the spelling keeps them apart and the rule file follows it.
"""
PAIRS = [("ʊ", "u"), ("ɪ", "i"), ("ɖ", "d"), ("ʈ", "t")]
