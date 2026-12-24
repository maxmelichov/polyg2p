"""Persian. The Wiktionary gold `fas_arab_narrow` mixes Tehran, Kabul and Dushanbe, `fas_arab_broad` is the classical reading.
Run as a script it writes the Tehran entries of the narrow file (the ones with æ or ɒ and none of ä ɑ ɔ ɪ ʊ) with their stress
(the acute accent) as ˈ:   uv run tools/collapse_fa.py fas_arab_narrow.tsv OUT.tsv   then eval_rules.py fa --gold OUT.tsv --stress
The fold is notation of that transcriber: æ ɒː for a ɑ, length on i u e o, aspiration, dental and devoicing marks, palatal kʲ ɡʲ,
ɹ ɾ for r, a raised ʰ after a vowel for the h at the end of a syllable (گناه), ɱ ɴ for n before f and ɢ, and what Tehran does not keep apart or drops: ق غ (q ɣ ʁ ɢ), ow / o, the glottal stop at the start and at the end."""
import re
import sys
import unicodedata

MARKS = "ʰʲː̪̥̃̊̄̈"


def collapse(s):
    s = re.sub("(?<=[æɒeiou\u0301ː])ʰ", "h", unicodedata.normalize("NFD", s))
    s = "".join(c for c in s if c not in MARKS and c != "́")
    for x, y in (("æ", "a"), ("ɒ", "ɑ"), ("ɣ", "ɢ"), ("q", "ɢ"), ("ʁ", "ɢ"), ("ɱ", "n"), ("ɴ", "n"), ("ʱ", "h"), ("χ", "x"), ("ɹ", "r"), ("ɾ", "r"), ("ɦ", "h"), ("ɲ", "n"), ("ŋ", "n"), ("w", "v"), ("ɛ", "e"), ("ɡ", "g")):
        s = s.replace(x, y)
    s = re.sub("ov(?![aeiouɑ])", "o", s)
    return re.sub("ʔ$", "", re.sub("^ʔ", "", s)).replace("mb", "nb")


if __name__ == "__main__":
    n = 0
    with open(sys.argv[2], "w", encoding="utf8") as f:
        for line in open(sys.argv[1], encoding="utf8"):
            w, p = line.rstrip("\n").split("\t")[:2]
            p = unicodedata.normalize("NFD", p)
            if re.search("[æɒ]", p) and not re.search("[ɑɔɪʊ‿]|ä", p):
                f.write(w + "\t" + re.sub("(.[̪̥̃̄̈]*)́", r"ˈ\1", p) + "\n")
                n += 1
    print(n)
