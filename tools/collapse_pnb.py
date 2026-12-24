"""Western Punjabi: the signs of the Wiktionary transcribers for the tones, the weak vowel after a last consonant and the long a.
The rising contour ˩˥ is the high tone (all but one of the development words that write it). The falling one is not folded: ˥˩ stands for the low tone
after an old voiced aspirate (بھابی) and for the high one where h was lost (پہاڑ)."""
import re


def collapse(s):
    s = s.replace("˦", "˥").replace("˨", "˩").replace("˩˥", "˥").replace("\u0325", "").replace("\u030a", "").replace("ɑ", "a").replace("v", "ʋ").replace("r", "ɾ")
    # the tone stands before or after the length mark, and the length mark is sometimes left out after a
    s = re.sub(r"([˥˩])ː", r"ː\1", s)
    s = re.sub(r"a(?!ː)(?![\u0300-\u036f])", "aː", s)
    # central vowels do not end a word (Hussain et al. 2020): the release of the last consonant
    s = re.sub(r"(?<![aeiouəɪʊɛɔãẽĩõũː˥˩\u0303])[əᵊ]$", "", s).replace("ᵊ", "")
    # a long consonant is written Cː or twice
    return re.sub(r"(t͡?ʃ|d͡?ʒ|[^aeiouəɪʊɛɔ\u0300-\u036f˥˩ː])ː([ʰʱ]?)", r"\1\1\2", s)
