#!/usr/bin/env python3
"""Slovene: the optional `sl.lex` from Sloleks 3.0 (CLARIN.SI 11356/1745, CC BY-SA 4.0), its manually checked entries only.
Every form gets the pronunciation of the reading that is most frequent in Gigafida; notation as in src/sl.rs.

usage: python3 tools/sl_lex.py Sloleks.3.0.zip OUT.tsv && target/release/build_lex OUT.tsv DATA_DIR/sl.lex
"""
import collections
import re
import sys
import unicodedata
import zipfile
from concurrent.futures import ProcessPoolExecutor

ENTRY = re.compile(r"<entry>.*?</entry>", re.S)
FORM = re.compile(r"<formRepresentations>.*?</formRepresentations>", re.S)
SPELLED = re.compile(r"<orthography\b.*?<form>([^<]+)</form>.*?</orthography>", re.S)
COUNT = re.compile(r"<measure [^>]*>(\d+)<")
MARKED = re.compile(r"<accentuation>\s*<form>([^<]+)</form>")
SAID = re.compile(r'<form script="IPA">([^<]+)</form>')


def plain(form):
    """An accented form as it is spelled: povéj, povej."""
    return re.sub("[\u0300-\u0302\u0325\u0323\u0311]", "", unicodedata.normalize("NFD", form)).replace("ə", "e").replace("ł", "l")


def read(job):
    path, name = job
    found = collections.defaultdict(collections.Counter)
    text = zipfile.ZipFile(path).read(name).decode("utf-8")
    for e in ENTRY.finditer(text):
        if "<status>MANUAL</status>" not in e[0]:
            continue
        for f in FORM.finditer(e[0]):
            spelled, said, marked = list(SPELLED.finditer(f[0])), SAID.findall(f[0]), MARKED.findall(f[0])
            for s in spelled:
                # several spellings in one place (povedi, povej): the reading with this spelling under its accents
                own = [p for p, m in zip(said, marked) if plain(m) == unicodedata.normalize("NFD", s[1])] if len(spelled) > 1 else said
                if own:
                    n = COUNT.search(s[0])
                    found[s[1].lower()][own[0]] += int(n[1]) if n else 0
    return {w: dict(c) for w, c in found.items()}


def house(ipa):
    """The narrow notation of Sloleks in that of src/sl.rs: no release or palatal signs, the stress mark before its vowel."""
    ipa = re.sub("[ⁿˡʷʲ\u032a]", "", ipa)
    for a, b in ("ɾ", "r"), ("ʦ", "ts"), ("ʧ", "tʃ"), ("ʤ", "dʒ"), ("ʣ", "dz"), ("ɪ", "j"), ("w", "u̯"), ("ʍ", "u̯"), ("ɱ", "m"), ("y", "i"):
        ipa = ipa.replace(a, b)
    return re.sub("ˈ([^aeiouəɛɔ]*(?:u̯[^aeiouəɛɔ]*)*)(?=[aeiouəɛɔ])", r"\1ˈ", ipa)


# schwas that no other form tells
SCHWA = {"danes": "dˈaːnəs", "sedem": "sˈeːdəm", "osem": "ˈoːsəm", "ves": "ʋˈəs", "vendar": "ʋˈəndar"}


def fleeting(word, words):
    """Is the e before the last consonant gone in the other forms (konec, konca; kakšen, kakšna), and so a schwa?"""
    m = re.fullmatch("(.*[bcčdfghjklmnprsštvzž])e([bcčdfghjklmnprsštvzž])", word)
    ends = ["a", "e", "i", "u", "o", "ega", "emu", "ih"]
    return m and sum(m[1] + m[2] + e in words for e in ends) >= 2 and not any(word + e in words for e in ends)


def main():
    path, out = sys.argv[1:]
    files = [n for n in zipfile.ZipFile(path).namelist() if n.endswith(".xml")]
    words = collections.defaultdict(collections.Counter)
    with ProcessPoolExecutor(4) as pool:
        for part in pool.map(read, [(path, n) for n in files]):
            for w, c in part.items():
                words[w].update(c)
    with open(out, "w", encoding="utf-8") as f:
        for w, c in sorted(words.items()):
            best = max(c, key=c.get)
            ipa = SCHWA.get(w) or house(best)
            if fleeting(w, words):
                ipa = re.sub("(ˈ.*[^ˈ])ɛ(?=u̯$|[^aeiouəɛɔː]+$)", r"\1ə", ipa)
            f.write(f"{w}\t{ipa}\n")
    print(len(words), "forms", file=sys.stderr)


if __name__ == "__main__":
    main()
