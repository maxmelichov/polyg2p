"""Pronunciations of medicine names from the respellings printed on US drug labels: `WEGOVY (wee-GOH-vee)`.

Input: the drug label and NDC files of openFDA (https://open.fda.gov/apis/drug/label/download/ and .../drug/ndc/download/, Public Domain
and CC0). Output: data/en_medicine_names.tsv, name<TAB>reading.

usage: en_medicine_labels.py > pairs.tsv                       name, respelling, number of makers (see there)
       en_medicine.py names pairs.tsv NDC.json.zip LEXICON.tsv > data/en_medicine_names.tsv
                      LEXICON: a list with the words of en.lex in its first column; those are left out, the lexicon comes first

A respelling is turned into ARPAbet unit by unit (`convert`); each phone is a tuple of the readings the letters allow, the
likeliest first. A respelling that does not fit the letters of the name, or that has a unit this cannot read, is left out.
"""
import collections, difflib, html, json, os, re, sys, zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
VOWELS = set("AA AE AH AO AW AY EH ER EY IH IY OW OY UH UW".split())
SEP = r"[-‐‑‒–—−·•'’´ˈ.‧∙ ]"
GIVEN_NAMES = {"kirsty", "bronzer", "microsphere", "multidose"}  # words of other texts too: Kirsty is a brand (kir-STEE) and a first name
FORMS = set("tablets tablet capsules capsule injection oral solution suspension topical cream gel extended-release delayed-release kit pen ointment lotion inhalation powder nasal spray ophthalmic for and use xr er sr hcl usp".split())


class Odd(Exception):
    """a respelling this cannot read"""


# --- respelling -> phones

ONSETS = [("tch", "CH"), ("ch", "CH"), ("sh", "SH"), ("zh", "ZH"), ("th", "TH"), ("ph", "F"), ("gh", "G"), ("wh", "W"), ("kh", "K"), ("ck", "K"), ("qu", "K W"), ("q", "K"), ("dj", "JH"), ("dh", "DH"), ("x", "K S")]
ONE = dict(b="B", d="D", f="F", g="G", h="HH", j="JH", k="K", l="L", m="M", n="N", p="P", r="R", s="S", t="T", v="V", w="W", y="Y", z="Z")
YOD = "bpfvmkgh"
WHOLE = {k: [tuple(p.split("/")) for p in v.split()] for k, v in {
    "one": "OW N", "you": "Y UW", "cise": "S AY Z", "sion": "ZH/SH AH N", "tion": "SH AH N", "eye": "AY", "eyes": "AY Z",
    "to": "T OW/UW", "do": "D OW/UW", "low": "L OW", "row": "R OW", "know": "N OW", "no": "N OW", "who": "HH UW", "two": "T UW", "ph": "F", "neigh": "N EY",
    "was": "W AA Z", "as": "AE S/Z", "is": "IH S/Z", "dew": "D UW", "view": "V Y UW", "she": "SH IY", "cue": "K Y UW", "kew": "K Y UW", "q": "K Y UW", "ada": "AE D AH"}.items()}


def consonants(s, name, first, nxt):
    o, i = [], 0
    while i < len(s):
        n = s[i + 1] if i + 1 < len(s) else nxt
        two = next(((a, b) for a, b in ONSETS if s.startswith(a, i)), None)
        if i and s[i] == s[i - 1] and s[i] != "x":
            i += 1
        elif first and i == 0 and s[i] == "x":
            o.append(("Z",)); i += 1
        elif two:
            a, b = two
            o += [("CH", "K", "SH")] if a == "ch" else [("TH", "DH")] if a == "th" else [(x,) for x in b.split()]
            i += len(a)
        else:
            c = s[i]
            if c == "c":
                o.append(("S",) if n and n in "eiy" or i and i + 1 == len(s) and s[i - 1] == "n" else ("K",))
            elif c == "g" and n and n in "eiy":
                o.append(("JH", "G") if re.search("g[eiy]|j", name) else ("G", "JH"))
            elif c == "n" and i + 1 < len(s) and s[i + 1] in "kg":
                o.append(("NG",))
                i += s[i + 1:] == "g"
            elif c == "s" and i and i + 1 == len(s):
                o.append(("S", "Z"))
            elif c in ONE:
                if c != "h" or not i:  # dhone
                    o.append((ONE[c],))
            else:
                raise Odd("letter " + c)
            i += 1
    return o


def vowel(v, coda, onset, stressed, name, last, before_vowel):
    """vowel letters and the letters after them -> phones, consonant letters left"""
    P = lambda *p: ([p], coda)
    if coda.startswith("r"):
        rr, R = coda[1:], ("R",)
        end = "" if rr == "e" else rr
        after = rr == "" and before_vowel
        if v in ("ah", "aa") or v == "a" and rr != "e":
            return [("AE", "EH", "AA") if after and v == "a" else ("AA",), R], rr
        if v in ("ai", "ay", "eh", "ea", "ei", "ae", "ayh", "a"):
            return [("EH", "IH") if v == "ea" else ("EH",), R], end
        if v in ("o", "oh", "oo", "aw", "au", "oa", "oe", "ou"):
            return [("AO", "UH") if v == "oo" else ("AO",), R], end
        if v in ("ee", "ie", "ih") or v in ("e", "i") and rr == "e":
            return [("IH",), R], end
        if v == "e":
            return ([("EH", "ER"), R] if after and stressed else [("ER", "EH")] if after else [("ER",)]), rr
        if v in ("i", "y"):
            return ([("IH", "ER"), R] if after else [("ER", "IH")]), rr
        if v in ("u", "uh"):
            if after or rr == "e":
                return ([("Y",)] if onset[-1:] and onset[-1] in YOD else []) + [("UH", "ER"), R], end
            return [("ER",)], rr
        if v in ("ye", "eye", "igh"):
            return [("AY",), R], rr
        if v in ("ew", "ue"):
            return [("UH",), R], rr
    m = re.fullmatch(r"([a-z]{1,2}?)e", coda)  # silent e
    if m and len(v) == 1 and (len(m[1]) == 1 or m[1] in ("th", "st", "ch")):
        if v == "i" and m[1] == "n":
            return [("IY", "AY")], m[1]
        if v == "i" and m[1] == "v":
            return [("IH", "AY")], m[1]
        return ([("Y",)] if v == "u" and onset[-1:] and onset[-1] in YOD else []) + [(dict(a="EY", e="IY", i="AY", o="OW", u="UW", y="AY")[v],)], m[1]
    if v in ("ahy", "igh", "ye", "eye") or v == "iy" and coda or v in ("y", "ie", "uy") and coda == "":
        return P("AY")
    if v in ("ay", "ai", "ey", "ae", "eigh", "aye", "ayh", "eyh"):
        return P("EY")
    if v == "eh":
        return P("EH") if stressed else P("EH", "AH", "IH") if coda or not last else P("EY", "EH", "AH", "IH")
    if v in ("ee", "ei", "ea", "eeh", "ie", "iy"):
        return P("IY")
    if v in ("ah", "aah", "aa"):
        return P("AA", "AE") if stressed else P("AH", "AA", "AE")
    if v in ("aw", "au", "augh", "awe"):
        return P("AO", "AA")
    if v in ("uh", "ugh"):
        return P("AH")
    if v in ("oh", "oe", "oa", "owe", "oeh"):
        return P("OW")
    if v == "ow":
        return P("AW", "OW") if re.search("ou|ow|au", name) else P("OW", "AW")
    if v in ("oy", "oi"):
        return P("OY")
    if v in ("oo", "ou", "ooh", "uu"):
        return P("UW")
    if v in ("ew", "ue", "eu", "ewe") or v == "u" and coda == "":
        yod = [("Y",)] if onset == "" or onset[-1] in YOD else []
        return yod + [("UW", "AH", "UH") if v == "u" and not stressed else ("UW",)], coda
    if v == "ih":
        return P("IH") if stressed else P("IH", "AH")
    if v == "a":
        if coda == "":
            return P("AE", "EY", "AA") if stressed else P("AH", "AE", "AA")
        return P("AE") if stressed else P("AE", "AH")
    if v == "e":
        if coda == "":
            return P("IY", "EH", "EY") if last else P("EH", "IY") if stressed else P("AH", "IH", "EH", "IY")
        return P("EH") if stressed else P("EH", "AH", "IH")
    if v in ("i", "y"):
        if coda == "":
            return P("IH", "AY", "IY") if stressed else P("IY") if last else P("IH", "AH", "IY")
        return P("IH") if stressed else P("IH", "AH")
    if v == "o":
        if coda == "":
            return P("OW") if stressed else P("OW", "AH")
        if last and coda == "l" and name.endswith("ole"):
            return P("AA", "AO", "OW")  # DEX-lan-SOE-pra-zol
        return P("AA", "AO") if stressed else P("AA", "AO", "AH")
    if v == "u":
        return P("AH", "UH")
    raise Odd("vowel " + v)


UNIT = re.compile(r"((?:qu|[bcdfghjklmnpqrstvwxz]|(?<![a-z])y(?=[aeiou])|(?<=[a-z])y(?=oo|ou|u|ah))*)"
                  r"(eigh|aye|eye|ahy|ayh|igh|augh|ugh|ooh|owe|oeh|ewe|aah|ye(?![nlstrm])|(?<=[a-z])ye|ah(?!r?[aeiou])|eh|ih|oh|uh|ay|aw|ow|ey|ew|oy|uy|iy|[aeiou]{1,2}|y)(.*)")


def unit(u, stressed, name, first, last, before_vowel):
    if u in WHOLE:
        return WHOLE[u]
    m = UNIT.fullmatch(u)
    if not m:
        if not re.fullmatch("[^aeiouy]+", u):
            raise Odd("unit " + u)
        if first and u != "ph" or u == "h":
            raise Odd("not a syllable " + u)  # H-chain, BHK-cells
        if len(u) > 1 and u[-1] in "lmnr" and not first:
            return consonants(u[:-1], name, first, "") + ([("ER",)] if u[-1] == "r" else [("AH",), (ONE[u[-1]],)])
        return consonants(u, name, first, "")
    on, v, coda = m.groups()
    if re.search("[aeiouy]", re.sub("e$", "", coda)) or v in ("io", "ia", "ua", "eo", "iu", "uo", "ao"):
        raise Odd("two syllables " + u)
    if on.endswith("y") and len(on) > 1:
        o = consonants(on[:-1], name, first, "") + [("Y",)]
    else:
        o = consonants(on, name, first, v[0])[on.startswith("pt") and first:]
        if o[:1] == [("JH", "G")] and "j" not in name and "g" + v[0] in name and u not in name:
            o[0] = ("G", "JH")  # geh-FIH-tih-nib: a syllable that is spelled anew has j for the soft sound
    p, rest = vowel(v, coda, on, stressed, name, last, before_vowel)
    if v == "eh" and p[0][0] == "EH" and not (stressed or first or coda):
        p = [("AH", "EH", "IH")]
    if o[-1:] == [("Y",)] == p[:1]:
        p = p[1:]
    if len(rest) > 1 and rest.endswith("e"):
        rest = rest[:-1]
        if rest in ("s", "c"):
            return o + p + [("S",)]
    return o + p + consonants(rest, name, False, "")


def convert(name, resp, stressed=None):
    """phones (tuples), stressed vowels (indices, the likeliest first), how the stress is printed: clear, marks (a tor" va stat' in: the main one
    first, then the second), several, one, none;
    `stressed`: the unit that has the main stress, whatever the label marks"""
    if re.search("[a-z]I[a-z]", resp):
        raise Odd("a capital I in small letters")  # traI-laIt: its own notation
    r = re.sub(r"\s*[-‐‑‒–—−·•.‧∙ˌ ]+\s*", "-", re.sub(r"[´’]", "'", resp.strip())).strip("-")
    us = [x for x in re.sub(r"(?<=[a-zA-Z])(['\"])(?=[a-zA-Z])", r"\1-", r).split("-") if x]
    second = [u.endswith('"') for u in us]
    if any(u.endswith("'") for u in us):
        cap = [u.endswith("'") for u in us]
    elif any(second):
        cap, second = second, [False] * len(us)  # one kind of mark: the main stress
    else:
        everything = len(us) > 1 and all(u.isupper() for u in us)
        # caps: a whole unit in capitals, or all but one letter of it; "Kres-tor" only starts with one
        cap = [not everything and (u.isupper() or len(u) > 2 and sum(c.isupper() for c in u) >= len(u) - 1) for u in us]
        if not any(cap) and us[0].islower() and sum(u[0].isupper() for u in us) == 1:
            cap = [u[0].isupper() for u in us]  # am-Zeek
    low = [re.sub("[^a-z]", "", u.lower()) for u in us]
    low = [u[:-1] if re.search("[aeiou][^aeiouy]e$", u) and n[:1] == "e" else u for u, n in zip(low, low[1:] + [""])]  # ox-AZE-e-pam: no silent e
    if stressed is not None and stressed < len(us) and not cap[stressed]:
        cap = [i == stressed or c and second[stressed] for i, c in enumerate(cap)]
        second = [False] * len(us)
    out, nuclei = [], []
    for k, u in enumerate(low):
        before_vowel = k + 1 < len(low) and re.match(r"[aeiou]|y(?![aeiou])", low[k + 1]) is not None and low[k + 1] not in ("one", "you")
        p = unit(u, cap[k] or second[k], name, k == 0, k == len(low) - 1, before_vowel)
        if out and p and p[0][0] not in VOWELS and (out[-1] == p[0] or out[-1][0] == p[0][0] == "S"):
            p = p[1:]
        v = [i for i, x in enumerate(p) if x[0] in VOWELS]
        nuclei.append(len(out) + v[0] if v else None)
        out += p
    if sum(n is not None for n in nuclei) == 1:
        return out, [n for n in nuclei if n is not None], "one"
    caps = [k for k in range(len(us)) if cap[k] and nuclei[k] is not None]
    marked = [nuclei[k] for k in range(len(us)) if second[k] and nuclei[k] is not None]
    if len(caps) == 1 and marked:
        return out, [nuclei[caps[0]]] + marked, "marks"
    if len(caps) < 2:
        return out, [nuclei[k] for k in caps], "clear" if caps else "none"
    a, b = caps[-2:]
    # the last of several, but the one before when that is the last unit (roe-PIN-i-ROLE, mown-JAHR-OH; other labels print roe-PIN-i-role)
    # or a letter alone (var-EN-I-kleen)
    first = [a, b] if b == len(us) - 1 or b - a == 1 and len(low[b]) == 1 else [b]
    return out, [nuclei[k] for k in first + [c for c in caps if c not in first]], "several"


# --- names and respellings

def skeleton(s):
    s = re.sub("[^a-z]", "", s.lower())
    for a, b in (("ph", "f"), ("ch", "k"), ("ck", "k"), ("c", "k"), ("q", "k"), ("x", "ks"), ("z", "s"), ("w", "v"), ("j", "g"), ("th", "t"), ("sh", "s"), ("h", "")):
        s = s.replace(a, b)
    return re.sub(r"(.)\1", r"\1", re.sub("[aeiouy]+", "a", s))


def fits(name, resp):
    return difflib.SequenceMatcher(None, skeleton(name), skeleton(resp), False).ratio()


def plain(raw):
    s = re.sub(r"\\u([0-9a-fA-F]{4})", lambda m: chr(int(m[1], 16)), raw.decode("utf8", "replace")).replace('\\"', '"')
    return re.sub(r"\s+", " ", re.sub("<[^>]*>?", "", html.unescape(s)))


# --- pairs -> names

def spelled_vowels(name):
    return len(re.findall("[aeiouy]+", name))


def place_stress(phones):
    """the vowel with the main stress when the label does not print it: the last but one when it is long or closed, else the one before"""
    v = [i for i, x in enumerate(phones) if x[0] in VOWELS]
    if len(v) < 3:
        return v[0]
    between = [x[0] for x in phones[v[-2] + 1:v[-1]]]
    closed = len(between) > 1 and not (len(between) == 2 and between[0] in "BPDTGKFV" and between[1] in "LR")
    heavy = closed or between and phones[v[-2]][0] in ("OW", "EY", "IY", "AY", "UW", "AO", "AW", "ER")
    return v[-2] if heavy else v[-3]


FIRST = dict(b="B", c="K S CH", d="D DH", f="F", g="G JH", h="HH", j="JH Y HH", k="K N", l="L", m="M", n="N", p="P F T S N", q="K", r="R", s="S SH Z", t="T TH CH SH Z",
             v="V F", w="W V", x="Z K S EH", z="Z S T")


LAST = dict(b="B P", c="K S", d="D T", f="F V", g="G JH NG ZH", j="JH G", k="K", l="L", m="M", n="N", p="P F", q="K", s="S Z SH", t="T TH", v="V F", x="S K Z", z="Z S",
            r="R")


def same_ends(name, phones):
    """does the reading begin with a sound of the first letter, and end in a vowel or a consonant like the name (not alata CANDLE-TREE)"""
    a, z = phones[0], phones[-1][0]
    first = a[0] in VOWELS or a[0] in ("Y", "W") if name[0] in "aeiou" else name[0] == "y" or bool(set(a) & set(FIRST[name[0]].split()))
    if name[-1] in "aiouy":
        return first and z in VOWELS and z != "ER"
    end = name.rstrip("e")[-1:]  # the last consonant, with or without a vowel for the e behind it: not dok-s-uh-roo-b, not COM-beh-vent-RES
    if name.endswith(("h", "que")):
        return first
    return first and (name[-1] in "ew" or z == "ER" and end == "r" if z in VOWELS else z in LAST.get(end, "").split())


def readings(name, printed):
    """[(phones, stresses, how, count, respelling)] of the respellings of a name that can be read, the most frequent first"""
    out = []
    for r, k in printed:
        r = re.sub(r"[- ](x-?r|e-?r|x-?l|s-?r|eks-ahr|ee-ahr|eks)$", "", r, flags=re.I) if spelled_vowels(name) < len(r.split("-")) else r  # extended release
        r = re.sub("^(d)h", r"\1", r, flags=re.I) if name.startswith("dh") else r  # Dhivy, DHI-VEE: the h is only copied from the spelling
        if name in r.lower().split("-") and r.lower() != name:  # QVAR-MDI: another word, not a pronunciation
            continue
        if fits(name, r) < 0.7 or r.lower().replace("-", "") == name and r == r.lower():
            continue
        try:
            p, s, how = convert(name, r)
        except Odd:
            continue
        n = sum(x[0] in VOWELS for x in p)
        if not p or not same_ends(name, p):
            continue
        if spelled_vowels(name) > 1 and any(not re.search("[aeiouy]", u.lower()) and u.lower() not in WHOLE for u in re.findall("[A-Za-z]+", r)):
            continue  # VIM-p-t: letters for a syllable
        # as many vowels as the name can have: not teriparatide with "injection" behind it, nor a part of the name; one less for a silent one
        # (Avodart, av'-dart), one more for names like Xtandi and Bimzelx
        low = spelled_vowels(re.sub("(?<=[^aeiouy])e$", "", name))
        if max(1, low - 1) <= n <= len(re.findall("[aeiouy]", name)) + bool(re.search("^[^aeiouy]{2}|^[qx]|[^aeiouy]{2}$", name)):
            out.append((p, s, how, k, r))
    return sorted(out, key=lambda t: -t[3])


IPA_VOWELS = dict([v.split("=") for v in "iː=IY i=IY ɪ=IH ᵻ=IH ə=AH ɐ=AH ʌ=AH æ=AE ɛ=EH eɪ=EY aɪ=AY oʊ=OW ɑː=AA ɔː=AO uː=UW u=UW ʊ=UH ɚ=ER ɜː=ER aʊ=AW ɔɪ=OY".split()])


def ending(name):
    """(vowels of the ending, vowels from the main stress to the end of the word, its reading) by data/en_medicine_stems.tsv; None without such an ending"""
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "data", "en_medicine_stems.tsv")
    rows = [l.rstrip("\n").split("\t") for l in open(path, encoding="utf8") if l[0] != "#"]
    best = max((r for r in rows if name.endswith(r[0])), key=lambda r: len(r[0]), default=None)
    if best is None:
        return None
    find = lambda t: [IPA_VOWELS[v] for v in re.findall("|".join(sorted(IPA_VOWELS, key=len, reverse=True)), t)]
    return find(best[1]), len(find(best[1].split("ˈ")[-1])) + int(best[2] or 0), best[1]


def arpabet(name, rs):
    """One reading of all the respellings (`rs`, each with the number of its makers). The number of syllables, the stress and every vowel are the
    ones of most makers; an ending of data/en_medicine_stems.tsv decides where the labels leave it open (as many makers for two places, only
    prints with several syllables in capitals, a letter with more than one sound)."""
    where = lambda p: [i for i, x in enumerate(p) if x[0] in VOWELS]
    sizes = collections.Counter()
    for t in rs:
        sizes[len(where(t[0]))] += t[3]
    spelled = spelled_vowels(re.sub("(?<=[^aeiouy])e$", "", name))
    size = max(sizes, key=lambda n: (sizes[n], -abs(n - spelled), any(t[2] != "none" and len(where(t[0])) == n for t in rs)))
    rs = [t for t in rs if len(where(t[0])) == size]
    tail, back, _ = ending(name) or ([], 0, "")

    place = collections.Counter()
    for p, s, how, k, r in rs:
        at = [where(p).index(i) for i in s]
        # several syllables in capitals: half for each, a little more for the one that is the main stress in most such prints
        for i in at if how == "several" else at[:1]:
            place[i] += k * (0.5 + 0.01 * (i == at[0]) if how == "several" else 1)
    if place:
        main = max(place, key=place.get)
        if 0 < back <= size and place[size - back] + 0.01 * len(rs) * max(t[3] for t in rs) >= place[main]:
            main = size - back
    else:
        main = where(rs[0][0]).index(place_stress(rs[0][0]))

    # every respelling read with that stress; a sound that a print allows but does not say first counts half
    prints, votes = [], [collections.Counter() for _ in range(size)]
    for p, s, how, k, r in rs:
        for unit_ in range(len(r)):
            try:
                q, t, _ = convert(name, r, unit_)
            except IndexError:
                break
            if t and where(q) and len(where(q)) == size and main in [where(q).index(i) for i in t]:
                prints.append((q, [where(q).index(i) for i in t], how, k))
                for v, i in zip(votes, where(q)):
                    for n, x in enumerate(q[i]):
                        v[x] += k if n == 0 else k / 2
                break
    best = [max(v, key=v.get) for v in votes]
    if place and main == 2 and main not in place and "AE" in votes[0]:
        best[0] = "AE"  # the stress is moved to the ending: the first syllable is no longer the weak one before it (zafirlukast)
    for i, x in enumerate(tail[::-1][:size], 1):
        if 2 * sum(k for q, at, how, k in prints if x in q[where(q)[-i]]) >= sum(k for q, at, how, k in prints):  # half of the makers allow it
            best[-i] = x
    same = lambda p, n: sum(p[i][0] == b for i, b in list(zip(where(p), best))[n:])
    p, at, how, k = max(prints, key=lambda t: (same(t[0], 0), same(t[0], max(0, size - len(tail))) if tail else 0, t[2] != "none", t[3]))
    v = where(p)
    p = [x[0] for x in p] + [""]
    vowels_r = {}
    for i, b in zip(v, best):
        if b != "ER" or p[i + 1] == "R":
            if p[i] == "ER" != b and p[i + 1] != "R":
                vowels_r[i] = " R"  # the r of ER stays when the vowel is another one
            p[i] = b
    second = {i for i in at if i != main and (i != size - 1 or how == "marks")} if how in ("several", "marks") else set()
    if not second and main >= 2 and p[v[0]] not in ("AH", "ER"):
        second = {0}
    return " ".join(x + ("1" if i == v[main] else "2" if i in {v[j] for j in second} else "0") * (x in VOWELS) + vowels_r.get(i, "") for i, x in enumerate(p[:-1])), how


def like_ending(name, ipa):
    """a weak ə or ɪ of the ending as data/en_medicine_stems.tsv has it (the spelling alone gives fluoxetine ɪ and duloxetine ə)"""
    row = ending(name)
    if not row:
        return ipa
    out, i = list(ipa), len(ipa) - 1
    for c in reversed(row[2].replace("ˈ", "")):
        while i >= 0 and out[i] in "ˈˌ":
            i -= 1
        if i < 0 or out[i] != c and (out[i], c) not in (("ɾ", "t"), ("ə", "ɪ"), ("ɪ", "ə")):
            return ipa
        if c in "əɪ":
            out[i] = c
        i -= 1
    return "".join(out)


def medicine_words(ndc):
    with zipfile.ZipFile(ndc) as z:
        rows = json.load(z.open(z.namelist()[0]))["results"]
    text = " ".join(" ".join([r.get("brand_name") or "", r.get("generic_name") or ""] + [a.get("name", "") for a in r.get("active_ingredients") or []]) for r in rows)
    return set(re.findall("[a-z][a-z'-]+", text.lower()))


def load_pairs(path, ndc):
    known = medicine_words(ndc) - GIVEN_NAMES
    d = collections.defaultdict(list)
    for l in open(path, encoding="utf8"):
        a, b, k = l.rstrip("\n").split("\t")[:3]
        if m := re.fullmatch("([a-z]{6,})-([a-z]{4})", a):  # adalimumab-aaty: four letters that mark the maker
            a, b = m[1], re.sub(f"-{m[2]}$", "", b.lower() if b.isupper() else b)
        if len(a) > 3 and re.fullmatch("[a-z]+", a) and a in known:
            d[a].append((b, int(k)))
    return {n: rs for n, v in sorted(d.items()) if (rs := readings(n, v))}


def names(path, ndc, lexicon):
    from en_convert import arpa_to_espeak
    print("# Medicine names and the reading printed on their US label. Built by tools/en_medicine.py from openFDA drug labels (Public Domain and CC0).")
    known = {l.split("\t")[0] for l in open(lexicon, encoding="utf8")}
    for n, rs in load_pairs(path, ndc).items():
        # a generic name whose label does not mark the stress is left to the rule of its ending
        if n not in known and not (ending(n) and all(r[2] == "none" for r in rs)):
            p = arpabet(n, rs)[0]
            ipa = like_ending(n, arpa_to_espeak(p, n))
            # a printed "ee" in the first syllable is not the weak vowel of re- and de- (wee-GOH-vee)
            print(n, ipa.replace("ᵻ", "i", 1) if re.match("[^0-2]*IY0", p) else ipa, sep="\t")


if __name__ == "__main__":
    if sys.argv[1:2] == ["names"] and len(sys.argv) == 5:
        names(*sys.argv[2:])
    else:
        sys.exit(__doc__)
