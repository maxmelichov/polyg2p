"""Pashto: one reading label per letter from a word and its Latin transcription (see tools/ur_align.py for Urdu).

The transcription is that of the Open Pashto-English Dictionary: it shows every vowel, the stress (an acute) and the consonants of
the southwestern (Kandahar) standard, which keeps all letters apart: ṣ̌ ʂ for ښ, ẓ̌ ʐ for ږ, c t͡s for څ, j d͡z for ځ.
own reading (c):  "=" the letter's one sound, "" silent, for و ي ی ې ه ا ... the vowel or glide it stands for
vowel after (v):  the unwritten vowel, "" if none.   A stressed vowel is its own class (á, ɑ́ ...).
Pashto has no long consonants (Elfenbein 1997, p. 737): a doubled one in the transcription is one sound.
"""
import re
import unicodedata

CONS = {
    "ب": "b", "پ": "p", "ت": "t", "ټ": "ʈ", "ث": "s", "ج": "ǰ", "چ": "č", "ح": "h", "خ": "x", "د": "d", "ډ": "ɖ", "ذ": "z", "ر": "r",
    "ړ": "ɽ", "ز": "z", "ژ": "ʒ", "ږ": "ʐ", "س": "s", "ش": "ʃ", "ښ": "ʂ", "ص": "s", "ض": "z", "ط": "t", "ظ": "z", "غ": "ɣ", "ف": "f",
    "ق": "q", "ک": "k", "ګ": "ɡ", "ل": "l", "م": "m", "ن": "n", "ڼ": "ɳ", "څ": "ʦ", "ځ": "ʣ",
}
# another consonant than the letter's own: the dictionary writes the assimilated or the spoken form (نب mb)
ALT = {"ن": {"m": .6, "ɳ": .8, "": 1.3}, "ب": {"p": .8, "w": 1.0}, "ف": {"p": .8}, "ق": {"k": .8}, "د": {"t": .8}, "ت": {"d": .9}, "ج": {"ʒ": .9}, "ز": {"s": .9, "ʒ": .9},
       "س": {"z": .9}, "ش": {"ʒ": .9}, "ک": {"ɡ": .9}, "ګ": {"k": .9}, "ض": {"d": .9}, "غ": {"x": .9}, "ح": {"": 1.2}, "ټ": {"t": .9}, "ډ": {"d": .9}, "ړ": {"r": .9}, "ر": {"ɽ": .9}, "ڼ": {"n": .9}}
V = "aɑəeiou"
VOW = {x + a for x in V for a in ("", "\u0301")}


def _v(x, c=0.0):
    return {x: c, x + "\u0301": c}


VOWL = {  # letter: reading -> cost
    "ا": {**_v("ɑ"), "": .3, **_v("a", 1.0), **_v("ə", 1.2)},
    "آ": {**_v("ɑ"), **_v("a", .8)},
    "أ": {"": 0, **_v("ɑ", .5)},
    "و": {"w": 0, **_v("o"), **_v("u"), "": .9},
    "ؤ": {"": 0, "w": .3, **_v("o", .2), **_v("u", .2)},
    "ي": {"y": 0, **_v("i"), **_v("e", .4), "": 1.0, **_v("ɑ", 1.0)},
    "ې": {**_v("e"), **_v("i", .5), "y": .6},
    "ۍ": {"y": 0},
    "ئ": {"": .1, "y": 0, **_v("i", .2), **_v("e", .5)},
    "ء": {"": 0},
    "ع": {"": 0},
    "ه": {"h": 0, **_v("a"), **_v("ə"), "": .5, **_v("e", 1.0)},
    "ۀ": {**_v("ə")},
}
VOWL["ی"] = VOWL["ي"]
VOWL["ے"] = VOWL["ي"]
LETTERS = set(CONS) | set(VOWL)
MARKS = re.compile("[ً-ٰٟٔـ‌‍‎‏]")

# the sounded spelling (data/rules/ps.rules)
STRESS = "ٗ"
MARK = {"a": "َ", "ə": "ٙ", "i": "ِ", "u": "ُ", "e": "ې", "o": "ۆ", "ɑ": "ٲ"}
OWN = {"i": "ێ", "u": "ۇ", "e": "ې", "o": "ۆ", "ɑ": "ٲ", "a": "َ", "ə": "ٙ"}
WRITE_C = {"=": "=", "": "ٮ", "y": "ي", "w": "و", "h": "ه"}
WRITE_C.update({c: l for l, c in CONS.items() if c not in ("s", "z", "t", "h")} | {"s": "س", "z": "ز", "t": "ت"})
WRITE_C["an"], WRITE_C["a\u0301n"] = MARK["a"] + "ن", MARK["a"] + STRESS + "ن"
WRITE_V = {"": ""}
for _x in V:
    WRITE_C[_x], WRITE_C[_x + "\u0301"] = OWN[_x], OWN[_x] + STRESS
    WRITE_V[_x], WRITE_V[_x + "\u0301"] = MARK[_x], MARK[_x] + STRESS

LAT = {"ṣ\u030c": "ʂ", "ẓ\u030c": "ʐ", "š": "ʃ", "ž": "ʒ", "č": "č", "ǰ": "ǰ", "ǧ": "ǰ", "c": "ʦ", "j": "ʣ", "γ": "ɣ", "ġ": "ɣ", "ḡ": "ɣ", "g": "ɡ", "ṭ": "ʈ", "ḍ": "ɖ", "ṛ": "ɽ",
       "ṇ": "ɳ", "ā": "ɑ", "ʿ": "", "ʾ": "", "v": "w", "ǝ": "ə"}


def norm(s):
    s = unicodedata.normalize("NFC", s).translate({0x643: 0x6A9, 0x6AF: 0x6AB, 0x649: 0x6CC, 0x629: 0x647, 0x6D5: 0x647, 0x6C1: 0x647, 0x625: 0x627, 0x671: 0x627, 0xA0: 32})
    return " ".join(MARKS.sub("", s).split())


def phones(t):
    """The transcription as a list of phones, or None if it has a sign that is none of the dictionary's."""
    t = unicodedata.normalize("NFC", re.sub(r"\([^)]*\)|\b[mf]\.", "", t).lower())
    out, k = [], 0
    t = t.replace("ṣ̌", "ʂ").replace("ẓ̌", "ʐ")
    for ch in unicodedata.normalize("NFD", t):
        out.append(ch)
    s = "".join(out)
    toks = re.findall("[^\u0300-\u036f][\u0300-\u036f]*", s)
    out = []
    for x in toks:
        acc = "\u0301" in x
        b = unicodedata.normalize("NFC", x.replace("\u0301", ""))
        b = LAT.get(b, b)
        if b in ("", " ", "-", "'"):
            continue
        if b not in "bptʈsǰčhxdɖzrɽʒʐʃʂɣfqkɡlmnɳʦʣyw" + V or len(b) != 1:
            return None
        out.append(b + ("\u0301" if acc else ""))
    return out


def align(w, p):
    """Labels [(own, vowel)] and the cost, or None. w: letters and spaces, p: phones."""
    n = len(p)
    st = {0: (0.0, None)}
    trail = []
    for k, ch in enumerate(w):
        new = {}
        last = k + 1 == len(w) or w[k + 1] == " "
        first = k == 0 or w[k - 1] == " "
        for pos, (cost, _) in st.items():
            cur = p[pos] if pos < n else None
            opts = []
            if ch == "ا" and last and not first and cur in ("a", "a\u0301") and p[pos + 1:pos + 2] == ["n"]:
                opts.append((pos + 2, cur + "n", 0.0))  # the Arabic adverbs in -an
            if ch in CONS:
                alt = {CONS[ch]: 0.0, **ALT.get(ch, {})}
                if cur in alt:
                    opts.append((pos + 1, "=" if cur == CONS[ch] else cur, alt[cur]))
                if "" in alt:
                    opts.append((pos, "", alt[""]))
            elif ch in VOWL:
                for r, c in VOWL[ch].items():
                    if r == "":
                        if ch == "ا" and not first:
                            c = .3 if k > 1 and w[k - 1] in "او" or last else 1.5
                        if ch == "و" and w[k - 1:k] == "خ":
                            c = .4
                        opts.append((pos, "", c))
                    elif cur == r:
                        if ch == "ه" and r[0] in "aəe" and not last:
                            c += .3
                        opts.append((pos + 1, r, c))
            else:
                opts.append((pos, "", 0.0))
            for e, own, c in opts:
                ends = [(e, 0.0)]
                if e > pos and e < n and p[e] == p[e - 1] and own not in VOW:
                    ends.append((e + 1, .02))
                for e2, gc in ends:
                    for e3, v, vc in [(e2, "", 0.0)] + ([(e2 + 1, p[e2], .05)] if e2 < n and p[e2] in VOW and own not in VOW and ch != " " else []):
                        t = cost + c + gc + vc
                        if e3 not in new or new[e3][0] > t:
                            new[e3] = (t, (pos, own, v))
        if not new:
            return None
        trail.append(new)
        st = new
    if n not in st:
        return None
    out, pos = [], n
    for new in reversed(trail):
        prev, own, v = new[pos][1]
        out.append((own, v))
        pos = prev
    out.reverse()
    return out, st[n][0]


def spell(w, lab):
    """The sounded spelling that the labels write."""
    return "".join((ch if WRITE_C[c] == "=" else WRITE_C[c]) + WRITE_V[v] if ch in LETTERS else ch for ch, (c, v) in zip(w, lab))
