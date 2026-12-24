"""Danish: the module is scored against its own lexicon source (held-out words), see docs/results/da.md.
This collapse is for WikiPron `dan_latn_narrow.tsv` comparisons only: drops diacritics, aspiration, stød,
stress and length, and merges the open front/back vowel pair a æ ɑ and the voiceless-stop notation.

The list mixes the conventions of several handbooks. The table "Comparison of transcription schemes" of Wikipedia "Help:IPA/Danish" sets them side by
side; what follows from it is folded, one line each in `notation`. Real differences (e / ɛ, ð / d, with or without j) are not. The lines that are a
judgement are marked here and listed in docs/results/da.md, and so are the older joins ɐ = a, ɶ = œ, ʌ = ɒ = ɔ, which do hide differences."""
import re
import unicodedata

V = "aeiouyæøåɛɔœɶɑɒʌəɐɪʊ"
M = r"[^\w\s]*"  # marks on a letter


def notation(s):
    s = re.sub(r"\s?[̠̪̻̺˕˗ˠˑ]", "", s)  # the approximant and velarisation marks of soft d
    s = re.sub(rf"t{M}\s?s{M}ʰ", "t", s)  # tˢ, tsʰ: the affricated t
    # schwa merged with the long vowel before it (die [ˈtiːi]), and [ɪ ʊ] for /jə və/ after one (læge [ˈleːɪ]); a judgement: ʊ can also be wə (tåge)
    s = re.sub(rf"([aeiouyæøɛɔœɑɒɶ])({M}ː?ˀ?)\s\1(?!{M}[ː̯])", lambda m: m[1] + m[2] + ("ɐ" if m[1] in "ɑɒ" else "ə"), s)
    s = re.sub(rf"(ːˀ?\s?)([ɪʊ])(?!{M}̯)", lambda m: m[1] + {"ɪ": "jə", "ʊ": "və"}[m[2]], s)
    s = re.sub(rf"[ɒʌ]{M}̯", "ɐ̯", s)  # the r-vowel
    # a syllabic consonant is a sonorant with schwa before or after it, and the list does not say which. Judgements: after a vowel (hule [ˈhuːl̩]) and after
    # l, ð doubled (kulde [ˈkʰull̩], spidde [ˈspiðð̩]) the schwa follows; elsewhere (gammel, hesten, måned) it comes before
    s = re.sub(rf"(ð{M}̩{M}\s?ð){M}̩", r"\1ə", s)
    s = re.sub(rf"([{V}]{M}ː?ˀ?\s?)([lnðmŋ])({M}?)[̩̍]", r"\1\2\3ə", s)
    s = re.sub(rf"(l[^\w\s̩]*ˀ?\s?l|ð[^\w\s̩]*ˀ?\s?ð){M}̩", lambda m: m[1][0] + "ə", s)
    s = re.sub(rf"(?<=[pbfvmʋ])({M}ˀ?\s?)m({M}?)[̩̍]", r"\1ən\2", s)  # hoppen: n after a labial
    s = re.sub(rf"(?<=[kɡgŋ])({M}ˀ?\s?)ŋ({M}?)[̩̍]", r"\1ən\2", s)  # pakken: n after a velar
    s = re.sub(rf"([lnmŋð])({M}?)[̩̍]", r"ə\1\2", s)
    s = re.sub("[iɪ]̯", "j", s)  # mig: j or ɪ̯
    s = re.sub("[uʊ]̯", "w", s)
    s = s.replace("ɒ̽", "ʌ")
    s = re.sub(r"ʁ([^\wæ]*)æ", r"ʁ\1ɛ", s)  # brist, grene after r: ɛ (Basbøll, Den Danske Ordbog) or æ (Grønnum)
    s = s.replace("r", "ʁ")
    return re.sub(rf"(?<=[ptk])({M}\s?)χ", r"\1ʁ", s)  # the devoiced r after p t k


def collapse_raw(s):
    s = notation(unicodedata.normalize("NFD", s))
    s = "".join(c for c in s if not unicodedata.combining(c))
    s = s.replace(" ", "").replace("ˈ", "").replace("ˌ", "").replace("ː", "").replace("ˀ", "")
    s = s.replace("ʰ", "").replace("ˢ", "")
    # final -er: ʌ in Den Danske Ordbog, ɐ in the others
    s = re.sub(rf"([{V}][^ʌ]*[^ʌ])ʌ$", r"\1ɐ", s)
    for a, b in [("æ", "a"), ("ɑ", "a"), ("ɐ", "a"), ("ʌ", "ɔ"), ("ɒ", "ɔ"), ("ɶ", "œ"), ("ʋ", "v"), ("g", "ɡ")]:
        s = s.replace(a, b)
    return s


def collapse(s):
    return re.sub(r"(.)\1", r"\1", s)
