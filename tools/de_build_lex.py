"""German word list with readings from Viëtor's pronunciation dictionary of 1921 for de-vietor.lex and de.l2s.

    uv run --no-project tools/de_build_lex.py vietor-1921.tsv OUT_DIR [--held N]

Source: "Viëtor 1921 - German pronunciation dictionary as open data", https://github.com/CasparDavi/vietor-1921, 36,779
entries, CC0 1.0: the word list of Wilhelm Viëtor, Deutsches Aussprachewörterbuch, 3rd edition revised by Ernst A. Meyer,
Leipzig 1921 (public domain), with the printed transcription.

Output (OUT_DIR): de_words.tsv (headwords and their regular inflected forms, word<TAB>IPA), de_held.tsv (`--held N`:
headwords with sha256("de-held|" + word) % N == 0, left out of the rest) and, if target/release holds the tools, de.l2s
(letter-to-sound trees trained on it, src/l2s.rs) and de-vietor.lex (every headword, and the inflected forms the trees
misread).

Changed here: the rows flagged as misplaced or disputed, and those whose consonants do not fit the spelling (`plausible`), are
dropped; ß after a short vowel is ss (spelling of 1996); the
notation is espeak-ng's `de` (ˈ right before the vowel, ɜ for -er, ɾ for r in the coda, ɑː); regular verb, noun and
adjective endings are added by rule (`inflect`), with the devoiced or voiced stem consonant they need.
"""
import argparse, hashlib, os, re, subprocess, sys, unicodedata

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
V = "aeiouyøɛɪʊʏœəɔɜɑɐæ"
SHORT = {"a": "a", "e": "ɛ", "ä": "ɛ", "i": "ɪ", "o": "ɔ", "u": "ʊ", "ö": "œ", "ü": "ʏ", "y": "ʏ"}
VOICE = {"b": ("p", "b"), "d": ("t", "d"), "g": ("k", "ɡ"), "s": ("s", "z"), "v": ("f", "v")}
# loan spellings of 1921 that are written otherwise now
MODERN = [("telephon", "telefon"), ("photo", "foto"), ("graphik", "grafik"), ("delphin", "delfin"), ("bureau", "büro")]
# rare nouns and names spelled like everyday words (kommende, chemischen, seines, jenen), a row with letters missing, a noun form that hides the verb
DROP = {"Kommende", "Chemischen", "Seine", "Diese", "Jen", "dementsprechend", "übertragen"}
# our own readings of everyday words the source does not have (Nacht), or has with a vowel no longer usual (starten with ɑː)
OWN = dict(x.split() for x in """
übertragen yːbɜtɾˈɑːɡən
nacht nˈaxt
soeben zoːˈeːbən
beurteilen bəˈʊɐtaɪlən
beurteilt bəˈʊɐtaɪlt
beurteilung bəˈʊɐtaɪlʊŋ
neueste nˈɔøəstə
neuesten nˈɔøəstən
neuester nˈɔøəstɜ
neuestes nˈɔøəstəs
reis rˈaɪs
betrug bətɾˈuːk
verbessern fɛɾbˈɛsɜn
verbessert fɛɾbˈɛsɜt
verbesserung fɛɾbˈɛsərʊŋ
verbesserungen fɛɾbˈɛsərʊŋən
tatort tˈɑːtˌɔɾt
horst hˈɔɾst
blödsinn blˈøːtzɪn
zuhause tsuːhˈaʊzə
zufriedenheit tsuːfrˈiːdənhaɪt
zutiefst tsuːtˈiːfst
lagerung lˈɑːɡərʊŋ
renovierung reːnoːvˈiːrʊŋ
gegebenenfalls ɡəɡˈeːbənənfˌals
kontaktieren kɔntaktˈiːrən
fotografieren foːtoːɡɾafˈiːrən
fotografiert foːtoːɡɾafˈiːɾt
fotografie foːtoːɡɾafˈiː
studentin ʃtuːdˈɛntɪn
präsidentin pɾɛːziːdˈɛntɪn
autorin aʊtˈoːrɪn
parameter parˈɑːmeːtɜ
demenz deːmˈɛnʦ
prost pɾˈoːst
edle ˈeːdlə
edlen ˈeːdlən
starten ʃtˈaɾtən
startet ʃtˈaɾtət
erhob ɛɾhˈoːp
aufmerksamkeit ˈaʊfmˌɛɾkzɑːmkaɪt
hobby hˈɔbiː
""".strip().split("\n"))
SEP = ["zurück", "zusammen", "herunter", "hinunter", "heraus", "hinaus", "herein", "hinein", "herum", "vorbei", "weiter", "nieder", "wieder",
       "nach", "auf", "aus", "bei", "ein", "fest", "fort", "frei", "her", "hin", "los", "mit", "vor", "weg", "ab", "an", "um", "zu", "da"]


def respell(w, tr):
    """ß after a short vowel is ss."""
    def one(m):
        a, b = m.group(1), m.group(2)
        v = b.lower()
        if a.lower() + v in ("ei", "ai", "au", "äu", "eu", "ie") or v not in SHORT:
            return m.group(0)
        return a + b + "ss" if SHORT[v] + "s" in tr else m.group(0)
    return re.sub("(.?)([aeiouäöüyAEIOUÄÖÜY])ß", one, w)


def convert(w, tr):
    """Viëtor's IPA of 1921 -> the notation of src/de.rs, or None."""
    s = unicodedata.normalize("NFC", tr)
    s = s.replace("(ˈ)", "").replace("(ˈ", "").replace("ʾ", "|").replace("ã", "ã").replace("õ", "õ")
    s = re.sub(r"\[[^\]]*\]", "", s).replace("-", "").replace("¹", "").replace("²", "")
    s = s.replace("ɔ̃", "O").replace("ã", "A").replace("ɑ̃", "A").replace("ɛ̃", "E").replace("æ̃", "E").replace("œ̃", "Q").replace("õ", "O")
    s = s.replace("ä̃", "E").replace("ĭ", "j").replace("ŭ", "w").replace("g", "ɡ").replace("R", "r").replace("ä", "ɛ").replace("ö", "œ")
    s = s.replace("ai", "1").replace("au", "2").replace("ɔy", "3")
    nuc = "aeiouyøɛɪʊʏœəɔAEOQ123æʌ"
    if re.search(f"[^{nuc}bcdfhjklmnprstvwxzçŋɡʃʒθð:·ˈ|]", s) or not s:
        return None
    # stress: the first mark is the primary, a second equal one is written secondary; no mark: the first full syllable
    marks = [m.start() for m in re.finditer("ˈ", s)]
    out, k, pend = "", 0, ""
    if not marks:
        m = re.search(f"[{nuc.replace('ə', '')}]", s)
        if not m:
            return None
        s = s[:m.start()] + "ˈ" + s[m.start():]
    for c in s:
        if c == "ˈ":
            pend = "ˈ" if k == 0 else "ˌ"
            k += 1
        elif c in nuc and pend:
            out += pend + c
            pend = ""
        else:
            out += c
    s = out.replace("|", "")
    if s.count("ˈ") != 1:
        return None
    # the length of an unstressed tense vowel (·) is written long, as espeak-ng does; a and ɛ are short there
    # -ig- before a vowel ending is short (reinigen, Beteiligung)
    if "ig" in w.lower():
        s = re.sub("(?<![ˈˌ])i[·:]?(?=[ɡ][əʊ])", "ɪ", s)
    s = re.sub("([aɛæ])·", r"\1", s).replace("·", "ː").replace(":", "ː")
    s = re.sub("([ˈˌ][^" + nuc + "]*)i(?=[" + nuc + "])", r"\1iː", s)
    s = re.sub("i(ː?)(?=[" + nuc.replace("ə", "") + "ˈˌ][" + nuc + "]?)", lambda m: "ɪ" if m.group(1) or True else "i", s)
    nuc += "ɜ"
    s = re.sub("ər(?=[^" + nuc + "ˈˌ]|$)", "ɜ", s)
    s = re.sub("ʊr(?=[^" + nuc + "ˈˌ]|$)", "ʊɐ", s)
    s = re.sub("(?<=[pbtdkɡ])r", "ɾ", s)
    s = re.sub("(?<=[" + nuc + "ː])r(?=[^" + nuc + "ˈˌ]|$)", "ɾ", s)
    s = s.replace("aː", "ɑː").replace("ʌ", "a").replace("tʃ", "ʧ").replace("dʒ", "ʤ")
    for a, b in (("1", "aɪ"), ("2", "aʊ"), ("3", "ɔø"), ("A", "ɑ̃"), ("E", "ɛ̃"), ("O", "ɔ̃"), ("Q", "œ̃"), ("æ", "ɛ")):
        s = s.replace(a, b)
    return s


# the letters each consonant sound of a reading can come from, and the sounds a letter needs
LICENCE = {"p": "pb", "b": "b", "t": "tdzc", "d": "dt", "k": "kcqgx", "ɡ": "gck", "f": "fvpw", "v": "vwufb", "s": "szcxßt", "z": "szcx",
           "ʃ": "sgcj", "ʒ": "gjz", "ç": "chg", "x": "chgj", "h": "h", "m": "mn", "n": "nmg", "ŋ": "nm", "l": "l", "r": "r", "ɾ": "r",
           "ɜ": "r", "j": "ijylgne", "w": "wuoy", "ʧ": "cztj", "ʤ": "gjdc", "\u0303": "nm"}
NEEDS = {"l": "lj", "m": "m\u0303", "k": "k", "f": "f", "b": "bp"}


def plausible(w, p):
    """False for a transcription that belongs to another headword (Kader `kaˈfeː`, frei `fraxt`): a consonant sound with no
    letter for it in this order, or a letter l m k f b without its sound."""
    w, i = w.lower(), 0
    for x in p:
        if x in LICENCE:
            j = next((k for k in range(i, len(w)) if w[k] in LICENCE[x]), None)
            if j is None:
                return False
            i = j if w[j] in "xzcqtgn" else j + 1
    nuc = abs(len(re.findall("[aeiouyäöü]+", w)) - len(re.findall("[" + V + "]+", p)))
    # n r t inside the word are sounded, at its end not always (Restaurant, Premier)
    inner = re.sub("[^aeiouyäöü]+$", "", w)
    if any(x in inner and not any(y in p for y in ys) for x, ys in (("n", "nmŋj\u0303"), ("r", "rɾɜɐ"), ("t", "tsʃʧ"))):
        return False
    # an o or u sound has a letter for it (the suffix row en `ɪˈoːnən` is -ion[en])
    v = p.replace("ɔø", "").replace("aʊ", "")
    if re.search("[oɔ]", v) and not re.search("o|au|a|å", w) or re.search("[uʊ]", v) and not re.search("u|o|w", w):
        return False
    # ɔø is spelled with two vowel letters (trat `trɔø` is the row of treu)
    if "ɔø" in p and not re.search("eu|äu|oi|oy|ui|uy|oe", w):
        return False
    # the letters a o u have a vowel of their kind
    if any(x in w and not any(y in p for y in ys) for x, ys in (("a", "aɑæɛeɔoʌ"), ("o", "oɔøœuʊwaʌəɑ"), ("u", "uʊʏywvɔøœəaɪɡkʌɑ"))):
        return False
    return nuc < 3 and all(any(y in p for y in NEEDS[x]) for x in set(w) if x in NEEDS)


def runs(w, p):
    """Vowel groups in the spelling and in the transcription."""
    return len(re.findall("[aeiouyäöüéèêàâ]+", re.sub("(?<=[aou])y(?=[aeiou])", "j", w.lower()))), len(re.findall("[" + V + "]+", re.sub("[ˈˌː\u0303]", "", p)))


SOUNDS = {"r": "rɾɜɐ", "n": "nŋɲm\u0303", "t": "tsʃʧʦd", "s": "szʃʒʦʧʤ", "l": "lj", "m": "m\u0303", "k": "kɡ", "f": "fv", "b": "bp", "d": "dtʤʧ",
          "g": "ɡkçxʒʤŋ", "p": "pbf", "h": "hçxʃʧftɡk", "w": "vwfuʊ", "z": "tszʦʧ", "o": "oɔøœuʊwə", "i": "iɪjaeɛ", "e": "eɛəɜøœɔaiɪ"}


def misfit(w, p):
    """How badly a transcription fits its headword: letters without any sound of theirs, vowel groups too many or too few."""
    a, b = runs(w, p)
    w = w.lower()
    return sum(x in w and not any(y in p for y in ys) for x, ys in SOUNDS.items()) + 2 * max(b - a, 0) + max(a - b - 1, 0)


def devoice(st, ph):
    """The phones of a stem before an ending with t or s, or at the end of the word."""
    d = {"b": "p", "d": "t", "ɡ": "k", "z": "s", "v": "f", "ʒ": "ʃ", "ʤ": "ʧ"}
    if st.endswith("ig") and ph.endswith("ɪɡ") and not ph.endswith("aɪɡ"):  # wenig, not zeig
        return ph[:-1] + "ç"
    if ph and ph[-1] in d and not (ph.endswith("v") and st.endswith("w")):
        ph = ph[:-1] + d[ph[-1]]
    if ph.endswith(("ɡl", "dl", "bl")):
        return ph
    # r after a vowel is a coda r now
    return re.sub("(?<=[" + V + "ː])r$", "ɾ", ph)


def voiced(st, ph):
    """The phones of a word before a vowel ending: Tag tɑːk -> Tage tɑːɡə."""
    c = st[-1:]
    if st.endswith("ig") and ph.endswith("ɪç"):
        return ph[:-1] + "ɡ"
    if c in VOICE and ph.endswith(VOICE[c][0]) and not st.endswith(("ss", "bb", "gg", "dd", "chs", "ps", "ts", "ks")) and not (c == "g" and st.endswith("ng")):
        return ph[:-1] + VOICE[c][1]
    if ph.endswith("ɜ"):
        return ph[:-1] + "ər"
    if ph.endswith("ʊɐ"):
        return ph[:-1] + "r"
    return re.sub("ɾ$", "r", ph)


def inflect(w, p):
    """Regular forms of a headword: (form, phones)."""
    lw = w.lower()
    if w[0].islower() and lw.endswith("en") and p.endswith("ən"):
        # an adjective or participle in -en (offen, geschlossen)
        yield from ((lw + a, p + b) for a, b in (("e", "ə"), ("en", "ən"), ("er", "ɜ"), ("es", "əs"), ("em", "əm")))
    if w[0].islower() and lw.endswith(("en", "ern", "eln")) and p.endswith(("ən", "ɜn", "əln")) and len(re.findall("[" + V + "]+", p)) > 1:
        if lw.endswith("en"):
            st, sp = lw[:-2], p[:-2]
            ends = [("e", "ə"), ("end", "ənt"), ("ende", "əndə"), ("enden", "əndən"), ("ender", "əndɜ")]
            e = "e" if st.endswith(("t", "d")) or re.search("[^aeiouäöüylrhmn][mn]$", st) else ""
            q = sp if e else devoice(st, sp)
            sch = {"": "", "e": "ə"}[e]
            if sp[-1:] in "ː" + V or not sp:
                q = sp
            weak = [(e + "t", sch + "t"), (e + "te", sch + "tə"), (e + "ten", sch + "tən"), (e + "tet", sch + "tət"), (e + "test", sch + "təst")]
            # nouns from the verb: Neigung, Neigungen, Leser, Leserin
            yield from ((st + a, sp + b) for a, b in (("ung", "ʊŋ"), ("ungen", "ʊŋən"), ("er", "ɜ"), ("ers", "ɜs"), ("ern", "ɜn"), ("erin", "ərɪn"), ("erinnen", "ərɪnən")))
            weak += [(e + "st", sch + "st")] if not st.endswith(("s", "ß", "z", "x")) else []
            yield from ((st + a, sp + b) for a, b in ends)
            yield from ((st + a, q + b) for a, b in weak)
            pp, ppp = st + e + "t", q + sch + "t"
        else:
            st, sp = lw[:-1], p[:-1]
            yield from ((st + a, sp + b) for a, b in (("t", "t"), ("te", "tə"), ("ten", "tən"), ("st", "st"), ("nd", "nt")))
            pp, ppp = st + "t", sp + "t"
        # participle and zu-infinitive of a separable verb; the ge- of a verb stressed on its first syllable
        first = re.match("[^" + V + "]*ˈ", p)
        if first and not lw.endswith("ieren"):
            for x in SEP:
                if lw.startswith(x) and len(lw) > len(x) + 3 and lw[len(x)] not in "l" + ("" if x != "ein" else "e"):
                    xp = SEPP[x]
                    if p.startswith(xp):
                        for g, gp in (("ge", "ɡə"), ("zu", "tsuː")):
                            tail, tp = (pp, ppp) if g == "ge" else (lw, p)
                            yield x + g + tail[len(x):], xp + gp + tp[len(xp):]
                            if g == "ge":
                                yield x + g + lw[len(x):], xp + gp + p[len(xp):]
                    break
            else:
                yield "ge" + pp, "ɡə" + ppp
        for a, b in (("e", "ə"), ("en", "ən"), ("er", "ɜ"), ("es", "əs")):
            if pp.endswith("t"):
                yield ("" if not first or lw.endswith("ieren") else "ge") + pp + a, ("" if not first or lw.endswith("ieren") else "ɡə") + ppp + b
        return
    if lw.endswith("e") and p.endswith("ə"):
        yield w + "n", p + "n"
        if w[0].islower():
            yield from ((w + a, p[:-1] + b) for a, b in (("r", "ɜ"), ("s", "əs"), ("m", "əm")))
        return
    if lw.endswith(("er", "el")) and p.endswith(("ɜ", "əl")):
        yield w + "s", p + "s"
        yield w + "n", p + "n"
        if w[0].isupper() and lw.endswith("er") and p.endswith("ɜ"):
            yield w + "in", p[:-1] + "ərɪn"
            yield w + "innen", p[:-1] + "ərɪnən"
        if w[0].islower():
            q = voiced(lw, p)
            yield from ((w + a, q + b) for a, b in (("e", "ə"), ("en", "ən"), ("er", "ɜ"), ("es", "əs")))
        return
    if lw.endswith(("en", "chen", "lein")) and p.endswith(("ən", "laɪn")):
        yield w + "s", p + "s"
        return
    if lw[-1] in "aeiouyäöü" or lw.endswith(("us", "um", "is", "os", "as", "on", "or", "eur", "ment", "at")) and w[0].isupper():
        if lw[-1] in "aeiouyäöü" and p[-1:] in "ː" + V:
            yield w + "s", p + "s"
        return
    q = voiced(lw, p)
    yield from ((w + a, q + b) for a, b in (("e", "ə"), ("en", "ən"), ("er", "ɜ"), ("es", "əs"), ("em", "əm")) if not (w[0].isupper() and a == "em"))
    if not lw.endswith(("s", "ß", "z", "x", "sch")):
        yield w + "s", p + "s"
    if w[0].islower() and lw.endswith(("t", "d", "s", "ß", "z")):
        yield from ((w + a, p + b) for a, b in (("este", "əstə"), ("esten", "əstən")))
    elif w[0].islower():
        yield from ((w + a, p + b) for a, b in (("ste", "stə"), ("sten", "stən")))


SEPP = {}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("out")
    ap.add_argument("--held", type=int, default=0)
    a = ap.parse_args()
    held = lambda w: a.held and int(hashlib.sha256(("de-held|" + w.lower()).encode()).hexdigest(), 16) % a.held == 0
    head, cand, drop = {}, {}, 0
    for l in open(a.src, encoding="utf8").read().splitlines()[1:]:
        f = l.split("\t")
        w, tr, reading, flags = f[0], f[1], f[9], f[10] if len(f) > 10 else ""
        w = re.sub("[¹²|·]", "", w).strip()
        if re.fullmatch("[A-Za-zÄÖÜäöüß]+-[a-zäöüß]+", w):
            w = w.replace("-", "")
        if not re.fullmatch("[A-Za-zÄÖÜäöüßéèêàâçñ]+", w) or len(w) < 2:
            continue
        # the headword eu- is read ɔy: the "onset" flag there is a false alarm
        if reading == "disputed" or "onset" in flags and not (w.lower().startswith("eu") and tr.replace("ˈ", "").startswith("ɔy")) or "without" in flags:
            drop += 1
            continue
        if tr.startswith("-") or tr.endswith("-") or w in DROP:
            drop += 1  # only a part of the word is transcribed
            continue
        if tr.endswith("[ə]") and w.endswith("e"):
            tr = tr[:-3] + "ə"
        p = convert(w, tr)
        if not p:
            drop += 1
            continue
        w = respell(w, tr)
        if "tz" in p and not re.search("[td]h?s", w):
            p = p.replace("tz", "ts")  # Mütze, nutz: a scan error
        # unstressed final -or is oːɐ̯ today (Doktor, Motor)
        if w.endswith("or") and p.endswith("ɔɾ") and not p.endswith("ˈɔɾ"):
            p = p[:-2] + "oːɾ"
        for x, y in MODERN:
            w = re.sub(x, y, re.sub(x.capitalize(), y.capitalize(), w))
        if not plausible(w, p):
            drop += 1
            continue
        cand.setdefault(w, []).append(p)
    for w, ps in cand.items():
        p = min(ps, key=lambda p: misfit(w, p))  # the first of the best: a headword can have a row that belongs to its neighbour
        a1, b1 = runs(w, p)
        if b1 > a1 or a1 - b1 > 1 and len(w) < 9 or misfit(w, p) > 2:
            drop += 1
            continue
        head[w] = p
    for x in SEP:
        for w in (x, x.capitalize()):
            if w in head and x not in SEPP:
                SEPP[x] = head[w]
        SEPP.setdefault(x, "\0")
    words, test = {}, {}
    for w, p in head.items():
        (test if held(w) else words)[w] = p
    forms = {}
    # the longer headword first: Jacken is Jacke + n, not Jack + en; but nationales is not Nationale (-eː) + s
    for w, p in sorted(words.items(), key=lambda x: (x[1].endswith("eː"), -len(x[0]))):
        for f, q in inflect(w, p):
            if f.lower() not in DROP and f not in head and f.lower() not in head and f.capitalize() not in head and not held(f):
                forms.setdefault(f, q)
    os.makedirs(a.out, exist_ok=True)
    f = lambda x: os.path.join(a.out, x)
    # the lexicon keeps the case only where it matters (weg / Weg); the trees see lower case
    low = {}
    for w, p in words.items():
        low.setdefault(w.lower(), {})[w] = p
    lex = {}
    for lw, d in low.items():
        rs = set(d.values())
        if len(rs) == 1:
            lex[lw] = next(iter(rs))
        else:
            for w, p in d.items():
                lex[w] = p
    fl = {}
    for w, p in forms.items():
        fl.setdefault(w.lower(), p)
    with open(f("de_head.tsv"), "w", encoding="utf8") as o:
        o.writelines(f"{w}\t{p}\n" for w, p in sorted(lex.items()))
    with open(f("de_forms.tsv"), "w", encoding="utf8") as o:
        o.writelines(f"{w}\t{p}\n" for w, p in sorted(fl.items()) if w not in lex)
    with open(f("de_words.tsv"), "w", encoding="utf8") as o:
        seen = set()
        for w, p in sorted(lex.items()) + sorted(fl.items()):
            if w.lower() not in seen and "ˌ" not in p:
                seen.add(w.lower())
                o.write(f"{w.lower()}\t{p}\n")
    with open(f("de_held.tsv"), "w", encoding="utf8") as o:
        o.writelines(f"{w.lower()}\t{p}\n" for w, p in sorted(test.items()))
    print(f"{len(head)} headwords ({drop} rows dropped), {len(test)} held out, {len(fl)} inflected forms", file=sys.stderr)
    bins = os.path.join(ROOT, "target", "release")
    if os.path.exists(os.path.join(bins, "train_l2s")):
        run = lambda *x: subprocess.run([os.path.join(bins, x[0]), *x[1:]], check=True)
        run("train_l2s", f("de_words.tsv"), f("de.l2s"), "--trees", "7", "--gain", "5", "--bag", "100", "--feat", "40",
            "--vowels", "aeiouyäöüéèêàâ", "--exceptions", f("de_exc.tsv"), "--test", f("de_held.tsv"))
        exc = {}
        for l in open(f("de_exc.tsv"), encoding="utf8"):
            w, p = l.rstrip("\n").split("\t")[:2]
            exc[w] = p
        exc.update(lex)
        for w, p in OWN.items():
            exc.pop(w.capitalize(), None)
            exc[w] = p
        with open(f("de_lex.tsv"), "w", encoding="utf8") as o:
            o.writelines(f"{w}\t{p}\n" for w, p in sorted(exc.items()))
        run("build_lex", f("de_lex.tsv"), f("de-vietor.lex"))


if __name__ == "__main__":
    main()
