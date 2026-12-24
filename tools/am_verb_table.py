"""Writes src/am_verbs.tsv, the Amharic verb table (which consonant of a verb form is long), from word counts of free text.

  am_verb_table.py count amh_data.txt train-00000-of-00001.parquet test-00000-of-00001.parquet > am.cnt
  am_verb_table.py table am.cnt > src/am_verbs.tsv

The texts (MIT; only counts are used), with the revision the shipped table was made from:
  https://huggingface.co/datasets/surafelkindu/Amharic_corpus   539315f3   amh_data.txt
  https://huggingface.co/datasets/BiniyamAjaw/amharic_dataset_v2   ffcb864d   data/*.parquet (needs pyarrow)

What comes from where:
  roots and their types   read off the counts (`strong`, `other_types`), then the corrections in EDITS
  templates, endings, prefixes   written from the grammar of the verb types; docs/results/am.md compares them with Praetorius 1879
  thresholds in `strong`   chosen with hand-marked words in view, among them Armbruster's verb tables (Ge'ez Frontier Foundation,
                           CC BY-SA 4.0). They are not read here and no root, type or form is taken from them.

A letter is split into consonant and vowel (FIDEL, arXiv 2611.20216); a root is what is left without affixes and vowels, and a shorter
attested root wins (SPLINTER, arXiv 2503.14433). The lines of the table are described in src/eth_verbs.rs.
"""
import collections, json, re, sys

WORD = re.compile("[\u1200-\u135A\u1380-\u138F\u2D80-\u2DDE\uAB01-\uAB2E]+")


def count(paths):
    """word counts of text, jsonl and parquet files (column `text`), printed most frequent first"""
    c = collections.Counter()
    for p in paths:
        if p.endswith(".parquet"):
            import pyarrow.parquet as pq
            for b in pq.ParquetFile(p).iter_batches(batch_size=1000, columns=["text"]):
                for t in b.column(0).to_pylist():
                    c.update(WORD.findall(t or ""))
        else:
            for l in open(p, encoding="utf-8", errors="ignore", newline="\n"):
                c.update(WORD.findall(json.dumps(json.loads(l), ensure_ascii=False) if p.endswith(".jsonl") else l))
    for w, n in c.most_common():
        print(w, n, sep="\t")


def emit(header, prefixes, endings, after, long_after, not_verbs, templates, roots):
    """the table. roots: root -> type"""
    by_length = lambda v: sorted(set(v), key=lambda x: (-len(x), x))
    for h in header:
        print("# " + h)
    for k, v in prefixes.items():
        print("P", k, " ".join(x or "-" for x in by_length(v)), sep="\t")
    for k, v in endings.items():
        print("E", k, v, sep="\t")
    print("S", " ".join(x or "-" for x in after), sep="\t")
    print("L", *long_after, sep="\t")
    print("X", " ".join(not_verbs), sep="\t")
    for l in templates.strip().splitlines():
        name, types, prefix_set, slots, ending = re.fullmatch(r"(\S+) +(\S+) +(\S+) +(.*?) +> (\S+)", l).groups()
        print("T", name, types, prefix_set, slots, ending, sep="\t")
    for k in sorted(set(roots.values())):
        print("R", k, " ".join(sorted(".".join(r) for r in roots if roots[r] == k)), sep="\t")


# ---- letters ----

ROWS = {0x1200: "h", 0x1208: "l", 0x1210: "h", 0x1218: "m", 0x1220: "s", 0x1228: "r", 0x1230: "s", 0x1238: "ʃ", 0x1240: "kʼ", 0x1250: "kʼ",
        0x1260: "b", 0x1268: "v", 0x1270: "t", 0x1278: "tʃ", 0x1280: "h", 0x1290: "n", 0x1298: "ɲ", 0x12A0: "ʔ", 0x12A8: "k", 0x12B8: "h",
        0x12C8: "w", 0x12D0: "ʔ", 0x12D8: "z", 0x12E0: "ʒ", 0x12E8: "j", 0x12F0: "d", 0x12F8: "d", 0x1300: "dʒ", 0x1308: "ɡ", 0x1318: "ŋ",
        0x1320: "tʼ", 0x1328: "tʃʼ", 0x1330: "pʼ", 0x1338: "sʼ", 0x1340: "sʼ", 0x1348: "f", 0x1350: "p"}
LABIAL = {0x1248: "kʼʷ", 0x1258: "kʼʷ", 0x1288: "hʷ", 0x12B0: "kʷ", 0x12C0: "hʷ", 0x1310: "ɡʷ"}
VOWELS = ["ə", "u", "i", "a", "e", "", "o"]
# eighth-order letters that are not labialized
IRREGULAR = {"ኧ": ("ʔ", "ə"), "ፘ": ("rj", "a"), "ፙ": ("mj", "a"), "ፚ": ("fj", "a"), "ሇ": ("h", "o"), "ቇ": ("kʼ", "o"), "ኇ": ("h", "o"),
             "ኯ": ("k", "o"), "ዏ": ("w", "o"), "ዯ": ("j", "o"), "ጏ": ("ɡ", "o"), "ፇ": ("sʼ", "o")}
GUTTURAL = ("h", "ʔ")
# letters that sound the same, written one way
SAME = str.maketrans("ሠሡሢሣሤሥሦጸጹጺጻጼጽጾዐዑዒዓዔዕዖኣሃሐሑሒሓሔሕሖኀኁኂኃኄኅኆኸኹኺኻኼኽኾ", "ሰሱሲሳሴስሶፀፁፂፃፄፅፆአኡኢአኤእኦአሀሀሁሂሀሄህሆሀሁሂሀሄህሆሀሁሂሀሄህሆ")


def split(ch):
    """(consonant, vowel) of a letter, "" for no vowel; None for another character"""
    if ch in IRREGULAR:
        return IRREGULAR[ch]
    row, order = ord(ch) & ~7, ord(ch) & 7
    if row in LABIAL:
        return None if order in (1, 6, 7) else (LABIAL[row], VOWELS[order])
    if row not in ROWS or ch in "\u1257\u12BF\u12D7":
        return None
    if order == 7:
        return ROWS[row] + "ʷ", "a"
    return ROWS[row], "a" if ROWS[row] in GUTTURAL and order == 0 else VOWELS[order]


LETTER = {}
for _c in map(chr, range(0x1200, 0x1358)):
    if split(_c) and _c.translate(SAME) == _c:
        LETTER.setdefault(split(_c), _c)


def spell(*slots):
    """word of letters (strings) and (consonant, vowel) pairs"""
    return "".join(s if isinstance(s, str) else LETTER.get(s, "?") for s in slots)


# ---- roots of three consonants ----

BEFORE = ["", "የ", "በ", "ለ", "ከ", "ስለ", "እንደ", "ወደ", "አለ", "ያለ", "ባለ", "ካለ", "ላለ", "ስላለ", "እና"]


def evidence(counts):
    """root -> how often each form was seen. The infinitive and the jussive write the type: A መስበር ይስበር, B መፈለግ ይፈልግ."""
    ev = collections.defaultdict(collections.Counter)
    for w, n in counts.items():
        if not 3 <= len(w) <= 9:
            continue
        for p in BEFORE:
            r = w[len(p):]
            s = [split(c) for c in r] if w.startswith(p) else []
            if len(s) < 3 or None in s:
                continue

            def at(i):
                return tuple(c for c, _ in s[i:i + 3]), tuple(v for _, v in s[i:i + 3]), r[i + 3:]

            def perfect(v, rest):
                return v[:2] == ("ə", "ə") and v[2] in ("ə", "u", "") and len(rest) <= 2 and (v[2] != "" or rest[:1] in tuple("ኩክሽን"))

            if len(s) >= 4 and r[0] in "መማ":
                t, v, rest = at(1)
                if len(rest) <= 2 and v[0] in ("", "ə") and v[1] == "ə" and v[2] in ("", "u", "i", "a"):
                    ev[t][("inf" if r[0] == "መ" else "cinf") + ("B" if v[0] else "A")] += n
            if p in ("", "የ", "እንደ", "ስለ", "ከ", "በ"):
                t, v, rest = at(0)
                if perfect(v, rest):
                    ev[t]["perf"] += n
                if v == ("ə", "", "o") and not rest:
                    ev[t]["ger"] += n
            if len(s) >= 4 and r[0] == "ተ":
                t, v, rest = at(1)
                if perfect(v, rest):
                    ev[t]["pperf"] += n
            if p in ("", "የ"):
                if len(s) >= 4 and r[0] in "ይትእ":
                    t, v, rest = at(1)
                    if v in (("", "ə", ""), ("", "ə", "u")) and not rest:
                        ev[t]["jusA"] += n
                    if v == ("ə", "", "a") and rest in ("ል", "ለች", "ሉ", "ለሁ", "ለን"):
                        ev[t]["impf"] += n
                if len(s) >= 4 and r[0] == "ያ":
                    t, v, rest = at(1)
                    if v == ("", "ə", "") and not rest:
                        ev[t]["cjusA"] += n
                if len(s) == 5 and r.startswith("አት"):
                    t, v, rest = at(2)
                    if v[:2] in (("", "ə"), ("ə", "")) and v[2] in ("", "u", "i"):
                        ev[t]["nimpB" if v[0] else "nimpA"] += n
    return ev


def affixed(root, counts):
    """an affix was taken for a consonant of the root: the shorter verb is attested and more frequent"""
    a, b, c = root
    f = lambda *s: counts.get(spell(*s), 0)
    own = f((a, "ə"), (b, "ə"), (c, "ə"))
    return (a == "j" or root == ("n", "b", "r")                                                        # ነበረ "was"
            or a in "tmlbknsɲ" and f((b, "ə"), (c, "ə")) + f((b, "a"), (c, "ə")) + f((b, "ə"), (c, "a")) > own
            or a == "t" and own * 5 < f((a, "ə"), (b, "ə"), (c, "u"))
            or c == "t" and f((a, "ə"), (b, "a")) + f((a, "a"), (b, "a")) + f("ተ", (a, "ə"), (b, "a")) > own
            or c in ("k", "n", "ʃ", "h") and f((a, "ə"), (b, "ə")) + f("አ", (a, "ə"), (b, "ə")) + f((a, "a"), (b, "ə")) > own
            or c in ("w", "ɲ") and f((a, "ə"), (b, "ə"), (c, "")) > 5 * own)                              # ሰጠው "gave him", ሰጠኝ "gave me"


def strong(counts):
    """root -> A, B, or D (seen in the passive, which is written alike for both types)"""
    roots = {}
    for r, e in evidence(counts).items():
        if r[1] in GUTTURAL or r[0] == "ʔ" or any(c.endswith("ʷ") for c in r) or affixed(r, counts):
            continue
        if r[0] == "t" and e["infA"] + e["infB"] + e["cinfA"] + e["jusA"] + e["impf"] < .05 * e["perf"]:
            continue                                                                                   # t- of the passive
        if e["perf"] + e["ger"] + e["impf"] + e["pperf"] < 5:
            continue
        if sum(e[k] > 1 for k in ("perf", "ger", "impf", "pperf", "infA", "infB", "jusA", "cinfA")) < 3:
            continue
        a = e["infA"] + e["jusA"] + e["nimpA"] + e["cinfA"] + e["cjusA"]
        # the infinitive of the passive is written like B: its part is estimated from the perfects
        b = e["infB"] * (e["perf"] + 1) / (e["perf"] + e["pperf"] + 1) + e["nimpB"]
        if a < .3 * (a + b) and e["perf"] < .1 * e["pperf"]:
            roots[r] = "D"
        elif a + b >= 8 and a / (a + b) >= .3:
            roots[r] = "A"
        elif a + b >= 8 and a / (a + b) < .05:
            roots[r] = "D" if e["perf"] < e["pperf"] else "B"
    return roots


# ---- roots of the other shapes ----

def other_types(counts):
    """C ማረከ, Q መሰከረ (four consonants), R ሰባበረ (repeated consonant), S ሰናበተ (a after the second), U ገባ and W ለካ (last consonant lost)"""
    f = lambda *s: counts.get(spell(*s), 0)
    shapes = {("a", "ə", "ə"): "C", ("ə", "ə", "ə", "ə"): "Q", ("ə", "a", "ə", "ə"): "R", ("ə", "a"): "W"}
    found = collections.defaultdict(set)
    for w in counts:
        s = [split(c) for c in w]
        if None in s or any(c.endswith("ʷ") for c, _ in s):
            continue
        for part in [s] + [s[1:]] * (w[0] == "ተ" and len(s) in (3, 5)):
            k = shapes.get(tuple(v for _, v in part))
            if k:
                found[k].add(tuple(c for c, _ in part))
    roots = {}
    for a, b, c in found["C"]:
        if a in "ʔhjst" or b in GUTTURAL or c == "ʔ":
            continue
        perf = lambda p: f(p, (a, "a"), (b, "ə"), (c, "ə")) + f(p, (a, "a"), (b, "ə"), (c, "u"))
        present = (f("ይ", (a, "a"), (b, ""), (c, "a"), "ል") + f("ይ", (a, "a"), (b, ""), (c, "a"), "ሉ") + f("የሚ", (a, "a"), (b, ""), (c, ""))
                   + f("ለመ", (a, "a"), (b, "ə"), (c, "")))
        if perf("") >= max(5, .2 * perf("ተ")) and present >= 3 and f((a, "a"), (b, ""), (c, "o")) >= 2:
            roots[a, b, c] = "C"
    for k, v in ("Q", "ə"), ("R", "a"):
        for a, b, c, d in found[k]:
            if a in "ʔj" or c in GUTTURAL or "ʔ" in (b, d):
                continue
            full = (a, "ə"), (b, v)
            short = (a, "ə"), (b, "" if k == "Q" else "a")
            perf = sum(f(p, *full, (c, "ə"), (d, e)) for p in ("", "ተ", "አ") for e in "əu")
            ger = sum(f(p, *short, (c, ""), (d, "o")) for p in ("", "ተ", "አ"))
            inf = sum(f(p, *short, (c, "ə"), (d, "")) for p in ("ማ", "ለማ", "በማ", "መ", "ለመ", "በመ"))
            prefixed = a in "tbklsn" and f((b, v), (c, "ə"), (d, "ə")) >= perf or (a, b) == ("s", "t")
            if perf >= 5 and ger >= 2 and inf >= 2 and not prefixed:
                roots[a, b, c, d] = "S" if k == "R" and b != c and (a, b) != (c, d) else k
    for a, b in found["W"]:
        if a in "ʔjt" or b in "ʔhj":
            continue
        inf = lambda v: sum(f(p, (a, v), (b, "a"), s) for p in ("መ", "ለመ", "በመ", "የመ") for s in "ትቱ")
        active, passive = (sum(f(p, (a, "ə"), (b, e)) for e in "au") for p in ("", "ተ"))
        i_a, i_b = inf(""), inf("ə") * active / (active + passive + 1)
        if (f((a, "ə"), (b, "a")) + f("ተ", (a, "ə"), (b, "a")) >= 5 and f((a, "ə"), (b, ""), "ቶ") + f("ተ", (a, "ə"), (b, ""), "ቶ") >= 3
                and i_a + i_b >= 8):
            if i_a / (i_a + i_b) >= .3:
                roots[a, b] = "U"
            elif i_a / (i_a + i_b) < .05 and active > .3 * passive:
                roots[a, b] = "W"
    return roots


# ---- corrections by hand, after reading the 420 most frequent marked words ----

# (root, new type or None, reason). `+X`: the type X is added to the one that was found
EDITS = [
    ("s.l", None, "ሰላም peace"),
    ("kʼ.n", None, "ቀናት days"),
    ("w.r", None, "ወራት months"),
    ("l.m", None, "ለማን for whom"),
    ("b.r", None, "በራስ by oneself"),
    ("tʼ.l", None, "ጠላት enemy"),
    ("n.sʼ", None, "ነፃ free"),
    ("z.m.n", None, "ዘመን time, era"),
    ("m.tʼ.n", None, "መጠን amount"),
    ("tʃʼ.w", None, "not a verb; no reason was written down, probably ጨዋታ game"),
    ("w.r.r", None, "no reason was written down, probably ወረራ invasion"),
    # nouns spelled like a perfect: with an ending of a noun they get no mark (template `noun`)
    ("n.ɡ.r", "+N", "ነገር thing"),
    ("kʼ.l.m", "+N", "ቀለም colour"),
    ("ɡ.d.b", "+N", "ገደብ limit"),
    ("w.s.n", "+N", "ወሰን border"),
    ("d.r.kʼ", "+N", "ደረቅ dry"),
    ("f.r.s", "+N", "ፈረስ horse"),
    ("z.f.n", "+N", "ዘፈን song"),
    ("ɡ.d.l", "+N", "ገደል cliff"),
    ("kʼ.m.r", "+N", "ቀመር formula"),
    ("m.z.z", "+N", "መዘዝ consequence"),
    ("d.w.l", "+N", "ደወል bell"),
    ("ʃ.kʼ.tʼ", "+N", "ሸቀጥ goods"),
    ("m.l.k.t", "QS", "both verbs exist: ተመለከተ looked, ያመላክታል indicates"),
    ("m.l.k.t", "+O", "መለከት trumpet"),
    ("m.s.r.t", "+O", "መሰረት foundation"),
    # the few roots whose perfect ends in ə
    ("s.tʼ", "E", "ሰጠ gave"),
    ("kʼ.r", "E", "ቀረ stayed away"),
    ("l.j", "E", "ለየ separated"),
    ("f.dʒ", "E", "ፈጀ used up"),
]
# words that only look like a verb form
NOT_VERBS = {
    "አስመራ": "Asmara", "በሉ": "say! (irregular verb)", "በላቸው": "say to them!", "በላቸዉ": "the same, other spelling",
    "ከነሱ": "from them", "ለነሱ": "for them", "የነሱ": "theirs", "በነሱ": "by them", "እንደነሱ": "like them", "ስለነሱ": "about them",
    "ሰሙን": "week", "በሰሙን": "in the week", "ሰራሽ": "made (ሰው ሰራሽ man-made)", "ለፋሽን": "for fashion", "ወጣት": "youth", "ረዳት": "assistant",
}


def edited(roots):
    for r, k, _ in EDITS:
        r = tuple(r.split("."))
        if k is None:
            roots.pop(r, None)
        elif k[0] != "+":
            roots[r] = k
        elif r in roots:
            roots[r] += k[1:]
    return roots


# ---- grammar ----

PREPOSITIONS = ["", "የ", "በ", "ለ", "ከ", "ስለ", "እንደ", "እስከ", "ወደ"]
with_prepositions = lambda s: [p + a for p in PREPOSITIONS for a in s.split(" ")]
PREFIXES = {
    # what may stand for the y- of the imperfect, and for the ya- of its causative
    "Y": with_prepositions("ይ ት እ ን ሊ ሲ ሚ አይ እንዲ እንዳይ ሳይ ባይ ካይ ላይ አት አን ልት ስት ምት እንድት እንዳት ልን ስን ምን እንድን ል ስ ም ብ ቢ ብት ብን"),
    "A": with_prepositions("ያ ታ አ ና ሊያ ሲያ ሚያ አያ እንዲያ እንዳያ ሳያ ልታ ስታ ምታ እንድታ እንዳታ ልና ስና ምና እንድና ላ ሳ ማ ቢያ ብታ ብና አታ አና"),
    "P": with_prepositions(" አል ያል") + "እየ በየ ስላል ካል ባል ላል እንዳል".split(),
    "N": with_prepositions(" አለ") + "ባለ ያለ ካለ ላለ ስላለ".split(),
    "G": PREPOSITIONS,
}
# the present ends in -alləhu -alləh -alləʃ -allətʃ -allu: the l is long
PRESENT = "a:ለ!ች a:ለ!ሁ a:ለ!ህ a:ለ!ሽ a:ለ!ን a:ሉ! a:ላ!ችሁ"
NOUN = "u: u:ን _:ን _:ህ _:ሽ _:ህን _:ሽን u:ት"
ENDINGS = {
    "P": "ə: ə:ች _:ኩ _:ክ _:ህ _:ሽ _:ን u: _:ኩት _:ኩህ _:ኩሽ a:ችሁ",
    "G": "o: a: ə:ው e: ə:ህ ə:ሽ ə:ን a:ችሁ wa:ል a:ለች ə:ዋል ə:ሃል ə:ሻል ə:ናል e:አለሁ e:ያለሁ a:ችኋል",
    "I": "_: u: i: a:ል ə:ው " + PRESENT,
    "J": "_: u: i:",
    "M": "u: i:",
    "N": "_: u: e: a:ቸው a:ችን a:ችሁ i:ያ wa:",
    "GB": "o: ə:ው ə:ሽ ə:ን wa:ል a:ለች ə:ዋል ə:ሃል ə:ሻል ə:ናል e:አለሁ e:ያለሁ a:ችኋል",
    "PW": "a: a:ች a:ሁ a:ህ a:ን a:ችሁ",
    "U": "u:",
    "IW": "a:ል " + PRESENT,
    "NW": "a:ት a:ቱ a:ቷ a:ታቸው a:ቴ a:ታችን",
    "GT": "o: a: ə:ው e: wa:ል ə:ዋል a:ለች ə:ናል",
    "A": "i: i:ው i:ዎች i:ነት i:ያን",
    "ə": "ə: ə:ች ə:ው ə:ኝ ə:ን ə:ህ ə:ሽ ə:ችው ə:ችኝ ə:ላቸው ə:ባቸው ə:በት ə:ለት u: u:ት u:ኝ u:ን a:ቸው a:ችሁ _:ሁ _:ህ _:ሽ _:ን _:ሁት _:ነው",
    "noun": NOUN,
    "nounə": NOUN + " ə:",
}
OBJECTS = " ው ዋ ሽ ህ ኝ ት ን ቸው ችሁ ልኝ ላት ለት ልን ባት በት ላቸው ባቸው ልህ".split(" ")
CLITICS = " ም ና ስ ን ንም".split(" ")
# name, types, prefix set, slots > endings. _t passive, _a and _as causative, _ta and _aa with a after the first consonant
TEMPLATES = """
perf     AB  P  1ə 2ə! 3 > P
perf_t   ABD P  ተ 1ə 2ə! 3 > P
perf_a   A   P  አ 1ə 2ə! 3 > P
perf_as  AB  P  አ ስ 1ə 2ə! 3 > P
perf_ta  ABD P  ተ 1a 2ə! 3 > P
perf_aa  ABD P  አ 1a 2ə! 3 > P
ger      B   G  1ə 2_! 3 > GB
ger      A   G  1ə 2_ 3 > G
ger_t    B   G  ተ 1ə 2_! 3 > G
ger_t    A   G  ተ 1ə 2_ 3 > G
ger_as   ABD G  አ ስ 1ə 2_! 3 > G
impf     B   Y  1ə 2_! 3 > I
impf     A   Y  1ə 2_ 3 > I
impf_as  ABD A  ስ 1ə 2_! 3 > I
impf_a   A   A  1ə 2_ 3 > I
impf_t   ABD Y  1ə! 2ə! 3 > I
impf_ta  ABD Y  1a! 2ə! 3 > I
juss     A   Y  1_ 2ə 3 > J
juss_a   A   A  1_ 2_ 3 > J
inf      A   N  መ 1_ 2ə 3 > N
inf_t    AD  N  መ 1ə! 2ə 3 > N
inf      B   N  መ 1ə 2ə! 3 > N
inf_as   ABD N  ማ ስ 1ə 2ə! 3 > N
inf_ta   ABD N  መ 1a! 2ə 3 > N
inf_a    A   N  ማ 1_ 2ə 3 > N
ag       B   N  1ə 2a! 3 > A
ag       A   N  1ə 2a 3 > A
ag_t     B   N  ተ 1ə 2a! 3 > A
ag_t     A   N  ተ 1ə 2a 3 > A
ag_as    ABD N  አ ስ 1ə 2a! 3 > A
ag_a     A   N  አ 1_ 2a 3 > A
perf     C   P  1a 2ə! 3 > P
perf_t   C   P  ተ 1a 2ə! 3 > P
perf_as  C   P  አ ስ 1a 2ə! 3 > P
ger      C   G  1a 2_ 3 > G
impf     C   Y  1a 2_! 3 > I
impf_t   C   Y  1a! 2ə! 3 > I
impf_as  C   A  ስ 1a 2_! 3 > I
perf     Q   P  1ə 2ə 3ə! 4 > P
perf_t   Q   P  ተ 1ə 2ə 3ə! 4 > P
perf_a   Q   P  አ 1ə 2ə 3ə! 4 > P
perf_as  Q   P  አ ስ 1ə 2ə 3ə! 4 > P
perf     RS  P  1ə 2a 3ə! 4 > P
perf_t   RS  P  ተ 1ə 2a 3ə! 4 > P
perf_a   R   P  አ 1ə! 2a 3ə! 4 > P
perf_a   S   P  አ 1ə 2a 3ə! 4 > P
perf_as  RS  P  አ ስ 1ə 2a 3ə! 4 > P
ger      Q   G  1ə 2_ 3_ 4 > G
ger      RS  G  1ə 2a 3_ 4 > G
ger_t    Q   G  ተ 1ə 2_ 3_ 4 > G
ger_t    RS  G  ተ 1ə 2a 3_ 4 > G
ger_a    Q   G  አ 1ə 2_ 3_ 4 > G
ger_a    RS  G  አ 1ə 2a 3_ 4 > G
ger_as   Q   G  አ ስ 1ə 2_ 3_ 4 > G
ger_as   RS  G  አ ስ 1ə 2a 3_ 4 > G
impf     Q   Y  1ə 2ə 3_! 4 > I
impf     RS  Y  1ə 2a 3_! 4 > I
impf_t   Q   Y  1ə! 2ə 3ə! 4 > I
impf_t   RS  Y  1ə! 2a 3ə! 4 > I
impf_a   Q   A  1ə 2ə 3_! 4 > I
impf_a   R   A  1ə! 2a 3_ 4 > I
impf_a   S   A  1ə 2a 3_! 4 > I
impf_as  Q   A  ስ 1ə 2ə 3_! 4 > I
impf_as  RS  A  ስ 1ə 2a 3_! 4 > I
perf     UW  P  1ə 2a! > PW
perf_t   UW  P  ተ 1ə 2a! > PW
perf_as  UW  P  አ ስ 1ə 2a! > PW
perfu    UW  P  1ə 2u! > U
perf_tu  UW  P  ተ 1ə 2u! > U
perf_asu UW  P  አ ስ 1ə 2u! > U
ger      W   G  1ə 2_! ት > GT
ger_t    W   G  ተ 1ə 2_! ት > GT
ger_as   W   G  አ ስ 1ə 2_! ት > GT
ger      U   G  1ə 2_ ት > GT
ger_t    U   G  ተ 1ə 2_ ት > GT
impf     W   Y  1ə 2a! > IW
impf     U   Y  1ə 2a > IW
impf_as  UW  A  ስ 1ə 2a! > IW
inf      U   N  መ 1_ 2a > NW
inf      W   N  መ 1ə 2a! > NW
inf_t    U   N  መ 1ə! 2a > NW
inf_as   UW  N  ማ ስ 1ə 2a! > NW
perf     E   P  1ə 2ə! > ə
perf_t   E   P  ተ 1ə 2ə! > ə
perf_as  E   P  አ ስ 1ə 2ə! > ə
noun     N   P  1ə 2ə 3 > noun
noun     O   P  1ə 2ə 3ə 4 > nounə
"""


def table(path):
    counts = collections.Counter()
    for l in open(path, encoding="utf-8"):
        w, n = l.split("\t")
        if int(n) < 2:
            break
        counts[w.translate(SAME)] += int(n)
    emit(["Amharic verbs: which consonant is long. Written from the grammar of the verb types; the roots and their types are read off word forms.",
          "T name, types, prefix set, slots (radical and vowel, _ none, ! long), endings"],
         PREFIXES, ENDINGS, sorted({a + b for a in OBJECTS for b in CLITICS}), ("a", "ቸው ችሁ"), NOT_VERBS, TEMPLATES,
         edited({**other_types(counts), **strong(counts)}))


if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.argv[1] not in ("count", "table"):
        sys.exit(__doc__)
    count(sys.argv[2:]) if sys.argv[1] == "count" else table(sys.argv[2])
