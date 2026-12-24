"""Moby Pronunciator II (Grady Ward, public domain; Project Gutenberg ebook 3205, mpron.txt) -> ARPAbet with stress digits.

`load(path)` -> {lower-case word: [phones, ...]} of the single words whose symbols are all English; `build_data.py` adds the ones
CMUdict does not list to en.lex.
"""
import re

SYM = {"&": "AE", "-": "AH", "@": "AH", "[@]": "ER", "(@)": "EH", "A": "AA", "aI": "AY", "AU": "AW", "Oi": "OY", "tS": "CH", "dZ": "JH", "D": "DH", "E": "EH",
       "eI": "EY", "hw": "W", "i": "IY", "I": "IH", "N": "NG", "O": "AO", "oU": "OW", "S": "SH", "T": "TH", "U": "UH", "u": "UW", "Z": "ZH", "j": "Y", "x": "K", "ju": "Y UW"}
CON = {"b": "B", "d": "D", "f": "F", "g": "G", "h": "HH", "k": "K", "l": "L", "m": "M", "n": "N", "p": "P", "r": "R", "s": "S", "t": "T", "v": "V", "w": "W", "z": "Z",
       "j": "Y", "R": "R", "O": "AO", "A": "AA", "N": "N"}
VOWELS = {"AE", "AH", "ER", "AA", "AY", "AW", "OY", "EH", "EY", "IY", "IH", "AO", "OW", "UH", "UW"}


def arpa(s, word):
    """One Moby transcription (`,k/E/m/@/'s/I/n/T//I/s/I/s`) as phones; None when a symbol is not an English sound."""
    out, stress = [], "0"
    for m in re.finditer(r"/([^/]*)/|(.)", s.replace("//Oi//", "/Oi/")):
        a, c = m.groups()
        if c in ("'", ","):
            stress = "1" if c == "'" or stress == "1" else "2"
            continue
        if a == "":
            continue
        x = SYM.get(a) if a is not None else CON.get(c)
        if x is None:
            return None
        for y in x.split():
            if y in VOWELS:
                if a == "-":
                    # the filler vowel of a syllabic l, n (pertinacity ,p/[@]/r't/-/n/&/s/I/t/i/): a stress written before it belongs to
                    # the next vowel
                    out.append("AH0")
                    continue
                if y == "UH" and out and out[-1][:2] == "AE":
                    out[-1] = "AW" + out[-1][2]
                    continue
                out.append(y + stress)
                stress = "0"
            elif y == "R" and out and out[-1][:2] in ("ER", "AH"):
                out[-1] = "ER" + out[-1][2]
            else:
                if y == "R" and out and out[-1][:2] == "OW":
                    out[-1] = "AO" + out[-1][2]
                if out and out[-1] == y:
                    continue
                out.append(y)
    if word.endswith("ish") and out[-2:] == ["S", "HH"]:
        out[-2:] = ["SH"]  # youngish: a bare sh
    if re.search(r"[^aeiou]ism$", word) and out[-2:] == ["Z", "M"] and out[-3] in ("IH0", "IH2"):
        out[-3:] = ["IH2", "Z", "AH0", "M"]
    if word.endswith("ical") and out[-3:] == ["K", "AH0", "L"] and out[-4] == "IY0":
        out[-4] = "IH0"
    if word.endswith("ology") and out[-2:] in (["JH", "IY0"], ["G", "IY0"]) and len(out) > 5:
        out[-2] = "JH"
    v = [i for i, x in enumerate(out) if x[-1].isdigit()]
    if len(v) == 1:
        out[v[0]] = out[v[0]][:2] + "1"
    elif not any(out[i][2] == "1" for i in v):
        return None
    if re.search(r"(ness|less|ress)$", word) and out[-2:] in (["EH0", "S"], ["IH0", "S"]):
        out[-2] = "AH0"
    if word.endswith("age") and out[-2:] == ["IY0", "JH"]:
        out[-2] = "IH0"
    if word.endswith("ing") and out[-2:] == ["IY0", "NG"]:
        out[-2] = "IH0"
    if word.endswith("ically") and out[-4:] == ["K", "AH0", "L", "IY0"]:
        del out[-3]  # basically: B EY1 S IH0 K L IY0 in CMUdict
    # a reading without an r that is written (underfed AH2 N D AH0 F EH1 D) is British or a slip; a silent final -er is not (atelier)
    if len(re.findall("r+", word.lower())) > sum(x == "R" or x[:2] == "ER" for x in out) and out[-1][:2] != "EY":
        return None
    return out


def names(path):
    """Words the file only has with a capital."""
    ws = {l.partition(" ")[0] for l in open(path, encoding="latin1", newline="").read().replace("\r\n", "\n").replace("\r", "\n").split("\n")}
    return {w.lower() for w in ws if not w.islower()} - {w for w in ws if w.islower()}


def load(path):
    words, cased = {}, {}
    for l in open(path, encoding="latin1", newline="").read().replace("\r\n", "\n").replace("\r", "\n").split("\n"):
        w, _, p = l.partition(" ")
        if not re.fullmatch(r"[A-Za-z][A-Za-z']+[A-Za-z]", w):
            continue
        q = arpa(p.strip(), w)
        if q:
            # Polish and polish: the common word comes first
            (words if w.islower() else cased).setdefault(w.lower(), []).append(q)
    for w, ps in cased.items():
        words.setdefault(w, []).extend(ps)
    return words
