"""Old Irish: the gold has two ways of writing the short vowels of unstressed syllables.

One transcriber writes the phoneme ə, the others its supposed allophones a e i ɪ ɨ (and ø ʉ o for u). Wiktionary "Appendix:Old
Irish pronunciation": "Its allophones are unclear: Blasse (2015) and Griffith (2016) give different interpretations".
Folded only after the first vowel of the word and before a consonant. Not folded: ə against u, and every final vowel.
"""
import re

FOLD = {**dict.fromkeys("aeiɪɨ", "ə"), **dict.fromkeys("oøʉ", "u")}


def collapse(s):
    m = re.search("[aeiouəɪɨøʉœ]+ː?", s)
    if not m:
        return s
    n = m.end()
    return s[:n] + re.sub("[aeiɪɨoøʉ](?=[^aeiouəɪɨøʉœː])", lambda x: FOLD[x[0]], s[n:])
