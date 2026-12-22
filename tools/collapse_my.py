"""Burmese. The gold (Wiktionary) writes the tones as accents on the vowel (à low, á high, a̰ creaky); the output
writes them as Chao letters after the syllable: one-to-one, so nothing is lost (`tones`).

`collapse` also joins ə and a̰ in a syllable that is not the last of the word: the entries write a prefix or an open
inherent vowel either way (အခန်း ʔəkʰáɴ, အခြား ʔa̰tɕʰá; သနပ် θənaʔ | θa̰naʔ), following the speech tempo."""
import re, unicodedata

LETTER = {"\u0300": "˨", "\u0301": "˥", "\u0330": "˥˧"}
V = "aeiouəɛɔɪʊ"


def tones(s):
    s = unicodedata.normalize("NFD", s).replace("\u200c", "").replace("\u200b", "").replace("\u030a", "\u0325").replace("\u0330\u0330", "\u0330")
    if "˨" in s or "˥" in s:
        return s.replace("\u0330", "")  # ours: the creaky mark repeats the tone letters
    # the entries write ာန် ာဏ် as an, other nasal rhymes as ɴ: one phoneme
    s = re.sub(rf"(?<=[{V}\u0300\u0301\u0330])n(?=$|[^{V}\u0325jw])", "ɴ", s)
    return re.sub(rf"([{V}])([\u0300\u0301\u0330])([{V}]?ɴ?)", lambda m: m[1] + m[3] + LETTER[m[2]], s)


def collapse(s):
    return re.sub(r"a˥˧(?=.)", "ə", tones(s))
