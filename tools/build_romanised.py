#!/usr/bin/env python3
"""Build data/hak_han.tsv and data/cdo_han.tsv: Chinese characters of Hakka (Sixian, Pha̍k-fa-sṳ) and of Eastern Min (Fuzhou, Bàng-uâ-cê)
in the spelling that data/rules/hak.rules and data/rules/cdo.rules read (src/romanised.rs).

    uv run tools/build_romanised.py SRC_DIR ZH_LEX OUT_DIR

SRC_DIR holds (licences in NOTICE) what tools/build_sinitic.py reads, and
  hakcert/*.ods    vocabulary lists of the Hakka proficiency test, Sixian (Hakka Affairs Council, data.gov.tw dataset 176002)
  beidasinitic/    https://github.com/lexibank/beidasinitic, raw/words.tsv: words of Hànyǔ fāngyán cíhuì (Peking University 1964)
  ciklin/DFDCharacters.txt   https://github.com/only3km/ciklinbekin: the index of characters of the Dictionary of the Foochow Dialect (1929)

A syllable is (onset, rime, tone class) with the classes of build_sinitic.py (1 dark level, 2 light level, 3 rising, 4 dark departing or
departing, 5 light departing, 6 dark entering, 7 light entering); onsets in IPA, rimes in the letters of the orthography.
"""
import collections
import csv
import glob
import html
import re
import sys
import unicodedata
import zipfile

import build_sinitic as sinitic

HAN = re.compile(r"[\u3400-\u9fff\uf900-\ufaff\U00020000-\U000323af]")

# --- Hakka ----------------------------------------------------------------------------------------------------------------------------

# initials of the official spelling of Taiwan (臺灣客家語拼音方案)
HAK_ONSET = {"b": "p", "p": "pʰ", "m": "m", "f": "f", "v": "v", "d": "t", "t": "tʰ", "n": "n", "l": "l", "g": "k", "k": "kʰ", "ng": "ŋ", "h": "h", "z": "ts", "j": "ts", "c": "tsʰ", "q": "tsʰ", "s": "s", "x": "s", "": ""}
HAK_TONE = {"ˊ": 1, "ˇ": 2, "ˋ": 3, "": 4}
HAK_LETTER = {"p": "p", "pʰ": "ph", "m": "m", "f": "f", "v": "v", "t": "t", "tʰ": "th", "n": "n", "l": "l", "k": "k", "kʰ": "kh", "ŋ": "ng", "h": "h", "ts": "ch", "tsʰ": "chh", "s": "s", "": ""}
HAK_MARK = {1: "\u0302", 2: "\u0300", 3: "\u0301", 4: "", 6: "", 7: "\u030d"}
# Meixian of the book of 1962: tone values, and initials that differ in the notation alone
MEI_TONE = {"44": 1, "11": 2, "31": 3, "52": 4, "1": 6, "5": 7}


def official(s):
    """`bodˋ` -> ("p", "ot", 6)."""
    m = re.fullmatch(r"(ng(?=[aeiou])|[bpmfvdtnlgkhzjcqsx]?)([aeiou][a-z]*|ng|m|n)([ˊˇˋ]?)", s)
    if not m:
        return None
    o, r, t = HAK_ONSET[m[1]], m[2], HAK_TONE[m[3]]
    r = re.sub(r"^ii", "ṳ", r)
    if r[-1] in "bd" or r[-1] == "g" and not r.endswith("ng"):
        if t not in (3, 4):
            return None
        r, t = r[:-1] + {"b": "p", "d": "t", "g": "k"}[r[-1]], {3: 6, 4: 7}[t]
    return o, r, t


def mark(r, sign, order):
    """The tone mark on the main vowel: the first letter of `order` that the rime has; of i and u the second."""
    if not sign:
        return r
    i = next((r.index(v) for v in order if v in r), None)
    if i is None:
        i = max(r.rfind("i"), r.rfind("u"), r.rfind("ṳ")) if re.search("[iuṳ]", r) else 0
    while i + 1 < len(r) and unicodedata.combining(r[i + 1]):
        i += 1
    return unicodedata.normalize("NFC", r[: i + 1] + sign + r[i + 1 :])


def pfs(syl):
    """("p", "ot", 6) -> `pot`."""
    o, r, t = syl
    if not o and r[0] == "i":
        r = "y" + (r if len(r) == 1 or r[1] not in "aeou" else r[1:])
    return HAK_LETTER[o] + mark(re.sub(r"u(?=[ae])", "o", r), HAK_MARK[t], "aoe")


def sheet(path):
    """Rows of the first cells of an .ods file."""
    x = zipfile.ZipFile(path).read("content.xml").decode("utf8")
    for r in re.findall(r"<table:table-row.*?</table:table-row>", x, re.S):
        yield [re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", c))) for c in re.findall(r"<table:table-cell[^>]*?(?:/>|>(.*?)</table:table-cell>)", r, re.S)][:3]


def hakka_words(src):
    """[(word, [syllables])] of the vocabulary lists: the headword and the variants in brackets that have a reading of their own."""
    out = []
    for path in sorted(glob.glob(src + "/hakcert/*.ods")):
        for c in sheet(path):
            if len(c) < 3 or not c[1] or not c[2]:
                continue
            cut = r"([（【(\[])"
            for w, s in ((re.split(cut, c[1])[0], re.split(cut, c[2])[0]), *zip(re.findall(r"[（(【]([^）)】]*)[）)】]", c[1]), re.findall(r"[（(【]([^）)】]*)[）)】]", c[2]))):
                w, s = "".join(HAN.findall(w)), [official(x) for x in re.sub(r"[，、。…]", " ", s.split("/")[0]).split()]
                if w and len(w) == len(s) and all(s):
                    out.append((w, s))
    return list(dict.fromkeys((w, tuple(s)) for w, s in out))


def meixian(city, value, pos, literary, s):
    m = re.match(r"^(.*?)([⁰¹²³⁴⁵]+)$", re.sub(r"[.\s]", "", value))
    if not m or m[2].translate(sinitic.SUP) not in MEI_TONE:
        return None
    v, t = m[1], MEI_TONE[m[2].translate(sinitic.SUP)]
    o = next((o for o in sinitic.ONSET if v.startswith(o) and len(v) > len(o)), "")
    r = v[len(o) :].replace("ɿ", "ṳ").replace("j", "i").replace("ii", "i").replace("ɛ", "e").replace("ɔ", "o").replace("ŋ", "ng")
    r = re.sub(r"^ə(?=.)", "ṳ", r)
    if (r[-1] in "ptk") != (t > 5):
        return None
    return {"ɲ": "ŋ", "ʦ": "ts", "ʦʰ": "tsʰ"}.get(o, o), r, t


# --- Eastern Min ----------------------------------------------------------------------------------------------------------------------

CDO_ONSET = {"b": "p", "p": "pʰ", "m": "m", "d": "t", "t": "tʰ", "n": "n", "l": "l", "g": "k", "k": "kʰ", "ng": "ŋ", "h": "h", "z": "ts", "c": "tsʰ", "s": "s", "": ""}
CDO_LETTER = {"p": "b", "pʰ": "p", "m": "m", "t": "d", "tʰ": "t", "n": "n", "l": "l", "k": "g", "kʰ": "k", "ŋ": "ng", "h": "h", "ts": "c", "tsʰ": "ch", "s": "s", "": ""}
# the numbers of the index are the traditional order: 1 上平, 2 上上, 3 上去, 4 上入, 5 下平, 7 下去, 8 下入
CDO_TONE = {1: 1, 2: 3, 3: 4, 4: 6, 5: 2, 7: 5, 8: 7}
CDO_MARK = {1: "\u0306", 2: "\u0300", 3: "\u0304", 4: "\u0301", 5: "\u0302", 6: "\u0301", 7: "\u0306"}
# rime of the index -> spelling in the close tones, in the open ones (departing and dark entering)
CDO_RIME = dict(zip("ung iu ing u ui eng yng ong i oeng oi oe eu y e o".split(), "ung|ong iu|eu ing|eng u|o ui|oi eng|aing ṳng|e̤ṳng ong|aung i|e e̤ng|ae̤ng oi|o̤i e̤|ae̤ eu|aiu ṳ|e̤ṳ a̤|a̤ o̤|o̤".split()))
# Fuzhou of the book of 1962
FU_TONE = {"44": 1, "52": 2, "31": 3, "213": 4, "242": 5, "23": 6, "4": 7}
FU_ONSET = {"x": "h", "ʦ": "ts", "ʦʰ": "tsʰ"}


def index_syllable(s):
    """`ding1` of the index -> ("t", "ing", 1); a stop is written `k` or `h`."""
    m = re.fullmatch(r"(ng(?=[aeiouy])|[lbgkdptzcnsmh]?)([a-z]+)([1-578])", s.strip())
    return (CDO_ONSET[m[1]], m[2], CDO_TONE[int(m[3])]) if m and (m[2][-1] in "kh") == (int(m[3]) in (4, 8)) else None


def buc(syl):
    """("t", "ing", 1) -> `dĭng`."""
    o, r, t = syl
    k = r[-1] if r[-1] in "kh" else ""
    body = r[:-1] if k else r
    base = body + "ng" if k == "k" else body
    s = CDO_RIME.get(base, base).split("|")
    s = s[-1] if t in (4, 5, 6) else s[0]
    if k:
        s = (s[:-2] if k == "k" else s) + k
    return CDO_LETTER[o] + mark(s, CDO_MARK[t], "aeo")


def index(path):
    """{character: [syllables]} of the index of 1929. `~~ziong1,zuong1~~` are two spellings of one reading, `~~ni1~~` is struck out."""
    out = {}
    for line in open(path, encoding="utf8"):
        f = line.rstrip("\n").split("\t")
        if len(f) > 1 and line[0] != "+":
            value = re.sub(r"~~(?:([^~,]*),)?[^~]*~~", lambda x: x[1] or "", f[1])
            for c in f[0].split(","):
                if len(c) == 1:
                    s = [x for x in map(index_syllable, value.split(",")) if x]
                    out.setdefault(c, []).extend(x for x in s if x not in out.get(c, []))
    return {c: v for c, v in out.items() if v}


def fuzhou(city, value, pos, literary, s):
    m = re.match(r"^(.*?)([⁰¹²³⁴⁵]+)$", re.sub(r"[.\s]", "", value))
    if not m or m[2].translate(sinitic.SUP) not in FU_TONE:
        return None
    o = next((o for o in sinitic.ONSET if m[1].startswith(o) and len(m[1]) > len(o)), "")
    return FU_ONSET.get(o, o), m[1][len(o) :], FU_TONE[m[2].translate(sinitic.SUP)]


# --- both -----------------------------------------------------------------------------------------------------------------------------


def common(c):
    try:
        return len(c.encode("gb2312")) == 2
    except UnicodeEncodeError:
        return False


class Mandarin:
    """The lexicon, the character book and the Middle Chinese classes, for both languages."""

    def __init__(self, src, lex):
        self.src = src
        self.py, self.t2s, self.freq, self.entries, self.votes, self.gy = sinitic.load(src, lex)
        self.trad = collections.defaultdict(list)
        for t, s in self.t2s.items():
            self.trad[s].append(t)
        self.word, self.known, self.default = {}, set(), {}
        sec = ""
        for line in open(lex, encoding="utf8"):
            f = line.rstrip("\n").split("\t")
            if f[0].startswith("["):
                sec = f[0]
            elif sec == "[chars]":
                self.default.update((c, f[0]) for c in f[1])  # the reading in words that the lexicon has without readings
            elif sec == "[words]":
                self.known.add(f[0])
                if len(f) > 2:
                    self.word[f[0]] = f[2].split()
        self.classes = None
        for c, v in self.py.items():
            # the suffix 儿 has no syllable of its own in Mandarin (r5); here it is the word
            self.py[c] = [p for p in v if p not in ("r5", "er5")] or v

    def book(self, place, read):
        rows = sinitic.listed(self.entries, self.votes, self.py, self.t2s, self.gy, [place], read)
        self.classes = sinitic.Classes([(x[2], x[3]) for x in rows if x[2]])
        return [(s, c, pos, p, cities[place]) for s, c, pos, p, cities in rows if cities[place]]

    def simple(self, w):
        return "".join(self.t2s.get(c, c) for c in w)

    def pinyin(self, w):
        s = self.simple(w)
        if len(self.word.get(s, [])) == len(s):
            return self.word[s]
        # a character with several readings has the default one in the words that the lexicon has without readings, none in others
        return [self.default.get(c, "") if s in self.known or len(self.py.get(c, [])) < 2 else "" for c in s]

    def position(self, s, p):
        for c in [s, *self.trad[s]]:
            q = self.classes.best(self.gy.get(c), p) if p else None
            if q:
                return q
        return None


def inferred(reg, pos, p):
    """The regular reading and its share of the votes."""
    x = reg.read(pos, p)
    return x, reg.dist(0, pos, p)[x[0]] * reg.dist(1, pos, p)[x[1]] * reg.dist(2, pos, p, x[0])[x[2]]


# a derived reading with a smaller share is right less than half of the time: the character is named as unread (docs/results/hak.md)
SURE = 0.5


def write(path, head, words, rows, spell):
    """words {word: [syllables]}, rows {(character, pinyin): (section, syllable)}."""
    first = {}
    order = ["list", "book", "inferred"]
    keys = sorted(rows, key=lambda k: (order.index(rows[k][0]), k[0], rows[k][2]))
    for c, p in sorted(rows, key=lambda k: rows[k][2]):
        first.setdefault(c, rows[c, p][1])
    written = collections.Counter()
    with open(path, "w", encoding="utf8") as f:
        f.write(head + "[words]\n")
        for w in sorted(words):
            plain = len(w) > 1 and [first.get(c) for c in w] == list(words[w])
            f.write(w + "\t" + ("" if plain else "-".join(map(spell, words[w]))) + "\n")
        for sec in (s for s in order if any(r[0] == s for r in rows.values())):
            f.write(f"[{sec}]\n")
            for k in keys:
                # a reading of another pinyin that is the first one says nothing new
                if rows[k][0] == sec and (rows[k][2] == 0 or rows[k][1] != first[k[0]]):
                    written[sec] += 1
                    f.write("\t".join([k[0], k[1] if rows[k][2] else "", spell(rows[k][1])]) + "\n")
    print(path, len(words), "words;", ", ".join(f"{written[s]} {s}" for s in order), "rows;", len(first), "characters")


def add_traditional(table, sources, read):
    """Rows for the traditional characters that one simplified character stands for (只: 只 and 隻): the lists are in traditional characters, so
    text in them needs no choice. `sources` {simplified: [traditional]}, `read(character, pinyin)` its row; only where the reading differs."""
    first = {k[0]: v[1] for k, v in table.items() if v[2] == 0}
    pinyin = collections.defaultdict(list)
    for s, p in sorted(table, key=lambda k: table[k][2]):
        pinyin[s].append(p)
    for s, cs in sources.items():
        for c in cs if len(cs) > 1 else []:
            rows = [(p, read(c, p)) for p in pinyin[s]]
            if c != s and rows and all(r for _, r in rows) and any(r[1] != table[s, p][1] for p, r in rows):
                for i, (p, r) in enumerate(rows):
                    table[c, p] = (r[0], r[1], i)


# characters that no source has, read as another one: 嘅 is a spelling of 个, the particle of the list, in texts of Hakka; 们 is 門, 着 is 著.
# 唔 is the usual spelling of 毋 "not"; the lists have it only in a sound word
HAK_SAME = {"嘅": "个", "唔": "毋", "们": "门", "着": "著"}
# One word of the lists has another reading (嬰兒仔 ò-, 營養 yìn-) than the book and both references of docs/results/hak.md: the book's stands
HAK_BOOK = "套婴悠抄桑橙营蓬"


def hakka(m, out):
    words = hakka_words(m.src)
    by_pinyin, by_char, whole, by_form = (collections.defaultdict(collections.Counter) for _ in range(4))
    forms = collections.defaultdict(list)
    for w, s in words:
        for c, p, x in zip(m.simple(w), m.pinyin(w), s):
            by_pinyin[c, p][x] += 1
            by_char[c][x] += 1
        for c, x in zip(w, s):
            by_form[c][x] += 1
            if c not in forms[m.simple(c)]:
                forms[m.simple(c)].append(c)
        if len(w) > 1:
            whole[m.simple(w)][s] += 1
    rows = m.book("Meixian", meixian)
    # Meixian -> Sixian: the rime that most characters of the list with the same rime, onset and Middle Chinese rhyme have
    votes = collections.defaultdict(collections.Counter)

    def keys(x, pos):
        return [("r", x[1]), ("r", x[1], x[0]), ("r", x[1], pos and pos[3], pos and pos[2])]

    for s, _, pos, p, r in rows:
        if (s, p) in by_pinyin:
            y = by_pinyin[s, p].most_common(1)[0][0]
            for k in keys(r[0], pos):
                votes[k][y[1]] += 1
            votes["o", r[0][0]][y[0]] += 1

    def sixian(x, pos):
        rime = x[1]
        for k in reversed(keys(x, pos)):
            top = votes[k].most_common(1)
            if top and sum(votes[k].values()) >= 3 and top[0][1] >= 0.6 * sum(votes[k].values()):
                rime = top[0][0]
                break
        return votes["o", x[0]].most_common(1)[0][0] if votes["o", x[0]] else x[0], rime, x[2]

    book = {}
    for s, _, pos, p, r in rows:
        book.setdefault((s, p), sixian(r[0], pos))
    reg = sinitic.Regular([(pos, p, r[0]) for _, _, pos, p, r in rows if pos])
    for d in (by_pinyin, by_char):
        for k in [k for k in d if k[0] in HAK_BOOK]:
            del d[k]
    table = {}
    for s in sorted(set(m.py) | set(by_char) | {a for a, _ in book}):
        own = m.py.get(s, []) or [""]
        for i, p in enumerate(own):
            b, v = book.get((s, p)), by_pinyin.get((s, p))
            if not v and i == 0:
                v = by_pinyin.get((s, ""))  # words that do not tell the Mandarin reading (係) count for the first one
            if not v and not (b and len(own) > 1):
                v = by_char.get(s)  # no word of the list with this Mandarin reading
            if v:
                # the most frequent reading; the book decides between those of one or two words
                table[s, p] = ("list", max(v, key=lambda x: v[x] + 1.5 * (x == b)), i)
            elif b:
                table[s, p] = ("book", b, i)
            elif common(s) and m.position(s, p):
                pos = m.position(s, p)
                x, share = inferred(reg, pos, p)
                if share >= SURE:
                    table[s, p] = ("inferred", sixian(x, pos), i)
    add_traditional(table, forms, lambda c, p: ("list", max(by_form[c], key=lambda x: by_form[c][x] + 1.5 * (x == book.get((m.simple(c), p)))), 0))
    for a, b in HAK_SAME.items():
        same = by_char[b].most_common(1)[0][0] if by_char[b] else next(v[1] for k, v in table.items() if k[0] == b)
        table = {k: v for k, v in table.items() if k[0] != a}
        table[a, ""] = ("list" if by_char[b] else "book", same, 0)
    head = """# Chinese characters of Hakka (Sixian) in Pha̍k-fa-sṳ, built by tools/build_romanised.py (sources and licences: NOTICE).
# [words] simplified form, reading; empty: the first readings of its characters. [list] character, simplified or, where one of those has several, traditional, Mandarin
# reading (empty: any other), reading in the vocabulary lists of the Hakka Affairs Council. [book] Meixian in the book of 1962, turned into Sixian. [inferred] from the
# sound correspondences.
"""
    write(out + "/hak_han.tsv", head, {w: v.most_common(1)[0][0] for w, v in whole.items()}, table, pfs)


# 蜀 is written for siŏh "one" (一 in the index); alone it is that word, in a word (蜀国) the name. 伓 "not" is a syllabic nasal in the vocabulary of 1964.
CDO_WORD = {"蜀": ("s", "ioh", 7)}


def eastern_min(m, out):
    idx = index(m.src + "/ciklin/DFDCharacters.txt")
    rows = m.book("Fuzhou", fuzhou)
    flat = lambda o: "l" if o == "n" else o  # one sound in the city
    rimes = collections.defaultdict(collections.Counter)
    for _, c, _, _, r in rows:
        if len(r) == 1 and len(idx.get(c, [])) == 1:
            a, b = r[0], idx[c][0]
            if a[2] == b[2] and flat(a[0]) == flat(b[0]):
                rimes[a[1], a[2] in (4, 5, 6)][b[1]] += 1

    def spelled(x, c):
        """A syllable of the book in the rimes of the index: a reading of the index that agrees, else the usual rime."""
        wide = x[2] in (4, 5, 6)
        for y in idx.get(c, []):
            if flat(x[0]) == flat(y[0]) and x[2] == y[2] and rimes[x[1], wide][y[1]]:
                return y
        v = rimes[x[1], wide] or rimes[x[1], not wide]
        return (x[0], v.most_common(1)[0][0], x[2]) if v else None

    book, trad = collections.defaultdict(list), collections.defaultdict(list)
    for s, c, _, p, r in rows:
        book[s, p].extend(x for x in (spelled(x, c) for x in r) if x)
    for c in idx:
        trad[m.t2s.get(c, c)].append(c)
    # -h counts as a stop for the regular correspondence
    stop = lambda x: (x[0], re.sub("h$", "ʔ", x[1]), x[2])
    train = [(m.classes.best(m.gy.get(c), m.py[s][0]), m.py[s][0], idx[c][0]) for s, cs in trad.items() for c in cs if len(m.py.get(s, [])) == 1 and len(idx[c]) == 1]
    train += [(pos, p, spelled(r[0], c)) for _, c, pos, p, r in rows]
    reg = sinitic.Regular([(pos, p, stop(x)) for pos, p, x in train if pos and x])

    def fit(c, p, x):
        pos, x = m.classes.best(m.gy.get(c) or m.gy.get(m.t2s.get(c, c)), p), stop(x)
        return (reg.dist(0, pos, p)[x[0]] + 1e-4) * (reg.dist(1, pos, p)[x[1]] + 1e-4) * (reg.dist(2, pos, p, x[0])[x[2]] + 1e-3)

    def choose(cand, b, p):
        """Of several readings the colloquial one of the book, else the most regular one for the Mandarin reading."""
        agree = [x for _, x in cand if x in b[-1:]]
        return agree[0] if agree else max(cand, key=lambda y: fit(y[0], p, y[1]) if p else 0)[1]

    table = {}
    for s in sorted(set(m.py) | set(trad) | {a for a, _ in book}):
        for i, p in enumerate(m.py.get(s, []) or [""]):
            # of the characters that are written so in simplified text the ones with this Mandarin reading (儿 for 兒, not the radical ìng)
            like = {c: max((m.classes.score(q, p) for q in m.gy.get(c, [])), default=1) if p else 1 for c in trad.get(s, [])}
            cand, b = [(c, x) for c in like if like[c] > 0.1 * max(like.values()) for x in idx[c]], book.get((s, p), [])
            if cand:
                table[s, p] = ("list", choose(cand, b, p), i)
            elif b:
                table[s, p] = ("book", b[0], i)
            elif any((s, q) in book and book[s, q] for q in m.py.get(s, [])):
                table[s, p] = ("book", next(book[s, q][0] for q in m.py[s] if book.get((s, q))), i)
    add_traditional(table, trad, lambda c, p: ("list", choose([(c, x) for x in idx[c]], book.get((m.t2s.get(c, c), p), []), p), 0))
    words = vocabulary(m, idx, trad, book, rimes, flat)
    words.update({w: [x] for w, x in CDO_WORD.items()})
    table["伓", ""] = ("book", ("", "ng", 1), 0)
    head = """# Chinese characters of Eastern Min (Fuzhou) in Bàng-uâ-cê, built by tools/build_romanised.py (sources and licences: NOTICE).
# [words] simplified form, reading; empty: the first readings of its characters. [list] character, simplified or, where one of those has several, traditional, Mandarin
# reading (empty: any other), reading in the index of 1929. [book] the book of 1962 and the vocabulary of 1964. No reading is inferred from sound correspondences.
"""
    write(out + "/cdo_han.tsv", head, words, table, buc)


def vocabulary(m, idx, trad, book, rimes, flat):
    """Words of the vocabulary of 1964 (Fuzhou): of the readings of each character the one that the word has there. The tone and the
    rime must agree; of several the one with the initial of the source, which writes the assimilation."""
    out = {}
    for r in csv.DictReader(open(m.src + "/beidasinitic/raw/words.tsv", encoding="utf8"), delimiter="\t"):
        w = "".join(HAN.findall(r["BENZI"]))
        s = re.findall(r"([^⁰¹²³⁴⁵₀₁₂₃₄₅，@]+)([⁰¹²³⁴⁵]+)[₀₁₂₃₄₅]*", r["VALUE"].split("，")[0].replace("ʦ", "ts"))
        if r["DOCULECT"] != "Fuzhou" or not 1 < len(w) == len(s) == len(r["BENZI"].replace(" ", "")) or re.search("[囗口]", w):
            continue
        got = []
        for c, (v, t) in zip(w, s):
            t, k = FU_TONE.get(t.translate(sinitic.SUP)), m.t2s.get(c, c)
            o = next((o for o in ("tsʰ", "ts", "tʰ", "t", "pʰ", "p", "kʰ", "k", "m", "n", "ŋ", "l", "s", "x", "h", "β", "ʒ") if v.startswith(o)), "")
            cand = [x for d in dict.fromkeys([c, *trad.get(k, [])]) for x in idx.get(d, [])] + [x for q in m.py.get(k, []) for x in book.get((k, q), [])]
            cand = [x for x in cand if x[2] == t and any(rimes[v[len(o) :], z][x[1]] for z in (False, True))]
            if not cand:
                break
            got.append(max(cand, key=lambda x: flat(x[0]) == flat(FU_ONSET.get(o, o))))
        else:
            out[m.simple(w)] = got
    return out


if __name__ == "__main__":
    lexicon = Mandarin(sys.argv[1], sys.argv[2])
    hakka(lexicon, sys.argv[3])
    eastern_min(lexicon, sys.argv[3])
