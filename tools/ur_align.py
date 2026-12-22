"""Urdu: one reading label per letter from a word and its phones (see tools/fa_align.py for the row format).

The phones come from the Devanagari spelling of the same word, read by src/hi.rs: Hindi writes the short vowels Urdu leaves
out. A consonant letter keeps its own sound (ق q, خ x, ز z), whatever the Hindi spelling has (क, ख, ज).
own reading (c):  consonants "=" (their one sound), "~" for a ن that nasalizes the vowel, the vowel letters their vowel, "" silent
vowel after (v):  "" ə ɪ ʊ     doubled (g): 0/1
"""
import re
import unicodedata

CONS = {
    "ب": "b", "پ": "p", "ت": "t", "ٹ": "ʈ", "ث": "s", "ج": "ɟ", "چ": "c", "ح": "h", "خ": "x", "د": "d", "ڈ": "ɖ", "ذ": "z",
    "ر": "ɾ", "ڑ": "ɽ", "ز": "z", "ژ": "ʒ", "س": "s", "ش": "ʃ", "ص": "s", "ض": "z", "ط": "t", "ظ": "z", "غ": "ɣ", "ف": "f",
    "ق": "q", "ک": "k", "گ": "ɡ", "ل": "l", "م": "m", "ن": "n",
}
ALT = {  # what a Hindi spelling may have for the letter, with a cost
    "ق": {"k": .15}, "خ": {"kʰ": .15}, "غ": {"ɡ": .15}, "ف": {"pʰ": .15}, "ز": {"ɟ": .2}, "ذ": {"ɟ": .2, "d": .5}, "ض": {"ɟ": .2, "d": .4},
    "ظ": {"ɟ": .2}, "ژ": {"ɟ": .3, "z": .2, "ʃ": .5}, "ش": {"ʂ": 0, "s": .5}, "ڑ": {"ɖ": .3}, "ڈ": {"ɽ": .4}, "ن": {"ɳ": 0, "ŋ": 0, "ɲ": 0, "m": .3},
    "م": {"n": .8}, "ل": {"ɭ": 0}, "س": {"ʃ": .8}, "ٹ": {"t": .8}, "ت": {"ʈ": .8}, "د": {"ɖ": .9}, "ج": {"z": .5}, "پ": {"f": .5},
}
LONG = {"aː", "iː", "uː", "eː", "ɛː", "oː", "ɔː"}
SHORT = {"ə", "ɪ", "ʊ"}
VOWL = {  # vowel letters: reading -> cost
    "ا": {"aː": 0, "": .3},
    "آ": {"aː": 0},
    "و": {"uː": 0, "oː": 0, "ɔː": 0, "ʋ": 0, "ʊ": .4, "": .6},
    "ی": {"iː": 0, "eː": 0, "ɛː": 0, "j": 0, "": .8, "aː": .8, "ɪ": .7},
    "ے": {"eː": 0, "ɛː": 0, "j": .5},
    "ۓ": {"eː": 0},
    "ئ": {"": 0, "j": .2, "ɪ": .3},
    "ؤ": {"oː": 0, "uː": 0, "ʊ": .3, "ʋ": .3, "": .5},
    "أ": {"": 0},
    "ء": {"": 0},
    "ع": {"": 0, "aː": .2},
    "ہ": {"h": 0, "": .3, "aː": .3, "eː": 1.0},
    "ھ": {"ʰ": 0, "h": .5},
    "ں": {"~": 0, "n": .5, "ŋ": .1},
}
LETTERS = set(CONS) | set(VOWL)


def norm(s):
    s = unicodedata.normalize("NFC", s)
    s = s.translate({0x64A: "ی", 0x649: "ی", 0x643: "ک", 0x647: "ہ", 0x6D5: "ہ", 0x629: "ہ", 0x6C3: "ہ", 0x625: "ا", 0x671: "ا", 0x640: None, 0x200C: None, 0x200D: None, 0x200E: None, 0x200F: None, 0x200B: None, 0xFEFF: None, 0xA0: " ", 0x6C0: "ۂ"})
    return re.sub("[ً-ْٰٕٖٔٗ٘]", "", s.replace("ۂ", "ہ"))


# what the model writes for each reading: the sounded spelling that data/rules/ur.rules reads
WRITE_C = {"=": "=", "": "ٮ", "~": "ں", "ʰ": "ھ", "aː": "ٲ", "iː": "ې", "eː": "ے", "ɛː": "ۓ", "oː": "ۆ", "ɔː": "ۏ", "uː": "ۇ", "ʋ": "ڤ", "j": "ي", "ɪ": "ِ", "ʊ": "ُ", "h": "ہ", "ən": "ٱ", "n": "ن"}
WRITE_V = {"": "", "aː": "ٰ", "ə": "َ", "ɪ": "ِ", "ʊ": "ُ"}
TOK = re.compile("(?:[kɡcɟʈɖtdpbɽmnlɾ]ʰ|[aiueoɛɔ]ː|.)")
FIN = {"i": "iː", "u": "uː", "o": "oː", "e": "eː", "a": "aː", "ɛ": "ɛː", "ɔ": "ɔː"}


def phones(s):
    """hi.rs output as a list of phones: no stress, long vowels with ː, a nasal vowel as the vowel and '~'."""
    s = unicodedata.normalize("NFD", s).replace("ˈ", "").replace("ˌ", "").replace("ʌ", "ə").replace("ã", "aː̃")
    s = re.sub("tc", "cc", re.sub("dɟ", "ɟɟ", s)).replace("w", "ʋ")
    s = re.sub("([aiueoɛɔ])(?!ː)", lambda m: FIN[m.group(1)], s)
    s = re.sub("(ː?)̃", r"\1~", s).replace("ːː", "ː")
    return [t for t in TOK.findall(s) if t.strip()]


MANUAL = {"ا": {"ən": 0, "eː": 1.0}, "ع": {"eː": .1, "oː": .5, "ɪ": 1.0}, "ی": {"ɪ": .3}, "ل": {"": 1.0}, "ھ": {"h": 1.0}, "ہ": {"oː": 1.0}}
SUN = "تثدذرزسشصضطظلن"


def readings(s):
    """The phones of a hand-written reading (tools/ur_readings.txt)."""
    s = "".join({"A": "aː", "I": "iː", "U": "uː", "E": "eː", "O": "oː", "Y": "ɛː", "W": "ɔː", "a": "ə", "i": "ɪ", "u": "ʊ"}.get(c, c) for c in s)
    return TOK.findall(s)


def align(w, p, manual=False):
    """Labels [(own, vowel, doubled)] and the cost, or None. w: Urdu letters without marks, p: list of phones.
    manual: a reading written by hand may also use -an, the silent l of al- and an unwritten aː (رحمن)."""
    n = len(p)
    st = {0: (0.0, None)}
    trail = []
    for k, ch in enumerate(w):
        new = {}

        def put(q, c, back):
            if q not in new or new[q][0] > c:
                new[q] = (c, back)

        nxt = w[k + 1] if k + 1 < len(w) else ""
        for pos, (cost, _) in st.items():
            opts = []  # (end, own label, cost, may double)
            cur = p[pos] if pos < n else None
            if ch in CONS:
                alt = {CONS[ch]: 0.0, **ALT.get(ch, {})}
                if cur is not None:
                    base = cur.rstrip("ʰ") if cur != "ʰ" else cur
                    asp = cur.endswith("ʰ")
                    if cur in alt:
                        opts.append((pos + 1, "=", alt[cur], True))
                    elif asp and nxt == "ھ" and base in alt:
                        opts.append((pos + 1, "=ʰ", alt[base], False))
                    elif asp and base in alt and ch in "بجدڈگ" and False:
                        opts.append((pos + 1, "=", .6, False))
                    # a doubled aspirate is written with the plain letter first: ccʰ
                    if pos + 1 < n and p[pos] == base and p[pos + 1] == base + "ʰ" and nxt == "ھ" and base in alt:
                        opts.append((pos + 2, "=ʰ2", alt[base], False))
                if manual and ch == "ل" and k and w[k - 1] == "ا" and nxt and nxt in SUN:
                    opts.append((pos, "", 1.0, False))
                if ch == "ن" and cur == "~":
                    opts.append((pos + 1, "~", 0.1, False))
            else:
                last, first = k + 1 == len(w), k == 0
                if manual and ch == "ا" and last and cur == "ə" and p[pos + 1:] == ["n"]:
                    opts.append((pos + 2, "ən", 0, False))
                for r, c in ({**VOWL[ch], **MANUAL.get(ch, {})} if manual else VOWL[ch]).items():
                    if r == "ən":
                        continue
                    # ی at the end is iː (ے is eː); ہ stands for aː only there; ا و ہ are rarely silent; a word does not
                    # begin with a bare consonant after ا ع
                    if ch == "ی" and last and r not in ("iː", "aː"):
                        continue
                    if ch == "ہ" and r in ("aː", "eː") and not last:
                        continue
                    if r == "" and ch == "ہ":
                        c = 1.0 if not last else .3 if pos and p[pos - 1] in SHORT or cur in SHORT else 1.2
                    elif r == "" and ch == "ا" and not first:
                        c = .2 if k > 1 and w[k - 1] == "و" and w[k - 2] == "خ" else 1.5
                    elif r == "" and ch == "و":
                        c = .1 if k and w[k - 1] == "خ" else 1.5
                    elif r == "" and ch == "ی":
                        c = 1.5
                    if first and r == "" and ch in "اع" and not (cur in SHORT or cur in LONG):
                        continue
                    if r == "":
                        opts.append((pos, "", c, False))
                    elif r == "ʰ":
                        opts.append((pos, "ʰ", 0 if k and w[k - 1] in CONS else 3, False))
                    elif cur == r:
                        opts.append((pos + 1, "~" if r == "ŋ" else r, c, r in ("ʋ", "j")))
            for e, own, c, dbl in opts:
                g = [(e, 0, 0.0)]
                if dbl and e < n and p[e] == p[e - 1]:
                    g.append((e + 1, 1, 0.05))
                for e2, gem, gc in g:
                    put(e2, cost + c + gc, (pos, own, "", gem))
                    if e2 < n and own not in LONG and (p[e2] in SHORT or manual and p[e2] == "aː"):
                        put(e2 + 1, cost + c + gc + (.05 if p[e2] in SHORT else 1.0), (pos, own, p[e2], gem))
        # the glide hi.rs writes between vowels has no letter
        for q in list(new):
            if q < n and p[q] == "j":
                c, b = new[q]
                if q + 1 not in new or new[q + 1][0] > c + .4:
                    new[q + 1] = (c + .4, b)
        if not new:
            return None
        trail.append(new)
        st = new
    if n not in st:
        return None
    out, pos = [], n
    for new in reversed(trail):
        _, (prev, own, v, g) = new[pos]
        out.append((own, v, g))
        pos = prev
    out.reverse()
    # =ʰ : the vowel after an aspirate belongs after ھ
    lab = []
    for own, v, g in out:
        lab.append([own, v, g])
    for i, x in enumerate(lab):
        if x[0].startswith("=ʰ"):
            if x[0] == "=ʰ2":
                x[2] = 1
            x[0] = "="
            if x[1] and i + 1 < len(lab):
                if not lab[i + 1][1]:
                    lab[i + 1][1] = x[1]
                x[1] = ""
    return [tuple(x) for x in lab], st[n][0]


def spell(w, lab):
    """The phones the labels stand for (what src/ur.rs builds), before the final touches."""
    out = []
    for ch, (own, v, g) in zip(w, lab):
        if own == "=":
            out += [CONS[ch]] * (1 + g)
        elif own == "ʰ":
            if out:
                out[-1] += "ʰ"
        elif own == "ən":
            out += ["ə", "n"]
        elif own:
            out += [own] * (1 + g)
        if v:
            out.append(v)
    return out


KEYP = {"k": "k", "q": "k", "kʰ": "k", "x": "k", "ɡ": "g", "ɡʰ": "g", "ɣ": "g", "c": "c", "cʰ": "c", "ɟ": "z", "ɟʰ": "z", "z": "z", "ʒ": "z", "t": "t", "tʰ": "t", "ʈ": "T", "ʈʰ": "T",
        "d": "d", "dʰ": "d", "ɖ": "D", "ɖʰ": "D", "ɽ": "D", "ɽʰ": "D", "p": "p", "pʰ": "p", "f": "p", "b": "b", "bʰ": "b", "s": "s", "ʃ": "S", "ʂ": "S", "m": "m",
        "ɾ": "r", "l": "l", "ɭ": "l", "ʋ": "w", "uː": "w", "oː": "w", "ɔː": "w", "j": "y", "iː": "y", "eː": "y", "ɛː": "y"}
KEYU = {**{k: KEYP[v] for k, v in CONS.items() if v in KEYP}, "ن": "", "ں": "", "و": "w", "ؤ": "w", "ی": "y", "ے": "y", "ۓ": "y"}


def key_p(p):
    o = ""
    for t in p:
        c = KEYP.get(t, "")
        if c and not o.endswith(c):
            o += c
    return o.replace("m", "")


def key_u(w):
    o = ""
    for ch in w:
        c = KEYU.get(ch, "")
        if c and not o.endswith(c):
            o += c
    return o.replace("m", "")
