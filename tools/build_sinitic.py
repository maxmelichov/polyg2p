#!/usr/bin/env python3
"""Build data/sinitic.tsv, the character readings of Nanchang (Gan), Changsha (Xiang) and Taiyuan (Jin) for src/sinitic.rs.

    uv run tools/build_sinitic.py SRC_DIR ZH_LEX OUT

SRC_DIR holds (licences in NOTICE):
  beidazihui/     https://github.com/lexibank/beidazihui, CC BY 4.0: raw/doc_edit.xml, the character readings of Hànyǔ fāngyīn
                  zìhuì (Peking University 1962) with the Middle Chinese class of each character
  guangyun.csv    https://github.com/nk2028/tshet-uinh-data, 韻書/廣韻.csv, CC0 1.0: Middle Chinese classes of the other characters
ZH_LEX is the Mandarin lexicon of the package (keys are its simplified characters and pinyin readings).

A character no source lists gets the reading that the listed characters of its Middle Chinese class and Mandarin syllable have
(regular correspondence): the most frequent whole syllable of the same class and Mandarin syllable, else onset, rime and tone
one by one, each from the narrowest group of characters that has examples. The function words that the book lacks are in FUNCTION.
"""
import collections
import csv
import re
import sys

CITY = ["Nanchang", "Changsha", "Taiyuan"]
SUP = str.maketrans("⁰¹²³⁴⁵", "012345")
ONSET = ["tʂʰ", "tʂ", "tʰ", "t", "pʰ", "p", "kʰ", "k", "ʦʰ", "ʦ", "ʨʰ", "ʨ", "m", "n", "ɲ", "ŋ", "l", "f", "ɸ", "s", "ʂ", "ɕ", "x", "h", "v", "z", "ʐ"]
ONSET.sort(key=len, reverse=True)
# tone value of the source -> number of the category (1 dark level, 2 light level, 3 rising, 4 dark departing, 5 light departing,
# 6 entering or dark entering, 7 light entering)
TONE = {
    "Nanchang": {"42": 1, "24": 2, "213": 3, "45": 4, "21": 5, "5": 6},
    "Changsha": {"33": 1, "13": 2, "41": 3, "55": 4, "21": 5, "24": 6},
    "Taiyuan": {"11": 1, "53": 3, "45": 4, "2": 6, "54": 7},
}
# the rhymes of the rising, departing and entering tones under the name of their level-tone rhyme
RHYME = dict(zip("董送屋腫用燭講絳覺紙寘旨至止志尾未語御麌遇姥暮薺霽祭泰蟹卦駭怪夬賄隊海代廢軫震質準稕術櫬櫛吻問物隱焮迄阮願月混慁沒很恨旱翰曷緩換末潸諫黠產襇鎋銑霰屑獮線薛"
                 "篠嘯小笑巧效皓号哿箇果過馬禡養漾藥蕩宕鐸梗映陌耿諍麥靜勁昔迥徑錫拯證職等嶝德有宥厚候黝幼寑沁緝感勘合敢闞盍琰豔葉忝㮇怗儼釅業豏陷洽檻鑑狎范梵乏",
                 "東東東鍾鍾鍾江江江支支脂脂之之微微魚魚虞虞模模齊齊祭泰佳佳皆皆夬灰灰咍咍廢眞眞眞諄諄諄臻臻文文文欣欣欣元元元魂魂魂痕痕寒寒寒桓桓桓刪刪刪山山山先先先仙仙仙"
                 "蕭蕭宵宵肴肴豪豪歌歌戈戈麻麻陽陽陽唐唐唐庚庚庚耕耕耕清清清青青青蒸蒸蒸登登登尤尤侯侯幽幽侵侵侵覃覃覃談談談鹽鹽鹽添添添嚴嚴嚴咸咸咸銜銜銜凡凡凡"))
VOICE = {**dict.fromkeys("幫端知精心莊生章書見影曉", "a"), **dict.fromkeys("滂透徹清初昌溪", "b"), **dict.fromkeys("並定澄從邪崇俟常船羣匣", "c"), **dict.fromkeys("明泥孃來日疑云以", "d")}
PLACE = {**dict.fromkeys("幫滂並明", "p"), **dict.fromkeys("端透定泥", "t"), **dict.fromkeys("知徹澄孃", "T"), **dict.fromkeys("精清從心邪", "s"), **dict.fromkeys("莊初崇生俟", "S"),
         **dict.fromkeys("章昌船書常日", "C"), **dict.fromkeys("見溪羣疑曉匣影云以", "k"), "來": "l"}


# rimes that the digital text has once or twice and the system of the city does not have: slips for the rime beside them
SLIP = {
    "Nanchang": {"iat": "iɛt", "iəu": "iɛu", "iau": "iɛu", "ɔ": "o", "n": "uŋ", "eu": "əu", "yø": "yɛ", "yŋ": "yn"},
    "Changsha": {"ə": "au", "ɜ": "au"},
    "Taiyuan": {"dtiau": "tiau", "æ": "æ\u0303", "ɛ": "iɛ", "yʔ": "yəʔ", "iɛʔ": "iəʔ", "eʔ": "əʔ", "uɛ": "uə", "ua\u0303": "uɒ\u0303", "ø": "ə", "yn": "yŋ", "ən": "əŋ"},
}


# Characters whose digitised onset, rime or tone differs from both references used for checking (docs/results/gan.md): that part is taken from
# the regular correspondence, never from the references, when that is clear (half of the votes) and the syllable exists.
SLIPS = {
    "Nanchang": ("外士确横匠球掉妓", "外件确存置船买短酸眉霉谜嚼", "院位常太运认研球虽置坐剑横硬吊胃卧掏傲糯钓嚼岔婿掉妓"),
    "Changsha": ("和下漂数石族完绝退休徐旋袖拆逆轿丑搅吝", "石却土包血饭拆梯驴搅", "回委类众调令满负例妇枪莫泉焦桂熊浑椒鹰悔枕熬"),
    "Taiyuan": ("古股存鼓烫剔", "和业活责域策摸轴舌鸽勺掐", "对与合活谋俗薄昆拾轴舌仆冤勺掐舀"),
}


# Characters of Nanchang whose value in the book stands against the two class rules of `correct` (aspiration, light entering tone): both or the only
# reference used for checking have it.
KEPT = "跌笨杂炸白习复宅实席或择拾族术疾突蚀蝶谍轴达俗获"
# Characters read by another reading of the book. 茸 铅 乐: its second reading; 给: the entry with the same class, kip being a slip (no p in Nanchang);
# 置 鼻 塑 have the entering tone (24, not 13) in Changsha, as their Nanchang readings tsət, pʰit, sɔk show.
OTHER = {
    "Nanchang": {"茸": ("l", "uŋ", 4), "给": ("tɕ", "i", 3)},
    "Changsha": {"置": ("ʈʂ", "ɻ̩", 6), "鼻": ("p", "i", 6), "塑": ("s", "o", 6), "铅": ("", "ye\u0303", 2)},
    "Taiyuan": {"乐": ("l", "uaʔ", 6)},
}


def syllable(city, value):
    """`ʨʰ.i.t.⁵` -> (onset, rime, tone category) in the symbols of the library."""
    m = re.match(r"^(.*?)([⁰¹²³⁴⁵]+)$", re.sub(r"[.\s]", "", value))
    if not m or m[2].translate(SUP) not in TONE[city]:
        return None
    s, t = m[1], TONE[city][m[2].translate(SUP)]
    on = next((o for o in ONSET if s.startswith(o) and len(s) > len(o)), "")
    r = s[len(on):]
    # a long vowel of the digital source stands for the nasal vowel of the book
    r = re.sub(r"(.)ː", lambda x: x[1] + "\u0303", r)
    r = {"ɿ": "ɹ̩", "ʅ": "ɻ̩", "n": "n̩" if not on else "n", "ŋ": "ŋ̩" if not on else "ŋ", "ʚ": "ɵ"}.get(r, r).replace("ɑ", "a")
    r = SLIP[city].get(r, r) if on or r != "n̩" else r
    if city == "Nanchang" and on == "ɸ":
        on = "f"  # f in the later descriptions; no contrast
        if r != "u" and r not in ("uŋ", "uk"):
            r = {"ui": "əi", "un": "ən", "ut": "ət"}.get(r, r[1:] if r[0] == "u" else r)
    if city == "Changsha" and on == "n":
        on = "l"  # n and l are one sound
    if city == "Changsha":
        r = {"ɤn": "ə\u0303", "ou": "ɤu"}.get(r, r)  # the nasal vowel of 展 善; one rime written in two ways
    if city == "Taiyuan":
        on = {"tʂ": "ʦ"}.get(on, on)  # no retroflex series
        if on == "v" and r == "uŋ":
            r = "əŋ"  # 文: the u is the v
    on = on.replace("ʦ", "ts").replace("ʨ", "tɕ").replace("tʂ", "ʈʂ")
    return on, r, t


def correct(city, syl, pos, literary, kept):
    """Corrections that hold for a whole class of characters."""
    if not syl or not pos:
        return syl
    o, r, t = syl
    stop = pos[0] in "並定澄從崇羣"
    # the voiced stops of Middle Chinese are plain in Xiang (唐, 才; the light level tone) and aspirated in Gan (直, 朋), if the tone is one of
    # theirs; a literary reading of Gan is plain (白 pɛt)
    if city == "Changsha" and stop and t == 2:
        o = o.replace("ʰ", "")
    # t for tɕ in the digital text of Changsha (九 久 灸, class 見)
    if city == "Changsha" and o == "t" and PLACE.get(pos[0]) == "k":
        o, r = "tɕ", "iɤu" if r == "ɤu" else r
    if city != "Nanchang":
        return o, r, t
    if stop and not literary and not kept and (t in (2, 5, 6) or t == 4 and pos[4] == "平") and o in ("p", "t", "k", "ts", "tɕ"):
        o += "ʰ"
    # no ts, s before in, it: 醒 has ɕ as its class, 出 tsʰət; 定 has the rime of its class
    if r in ("in", "it") and o == "s" and pos[0] in "心邪":
        o = "ɕ"
    if r in ("in", "it") and o in ("ts", "tsʰ", "s"):
        r = "ə" + r[1]
    if r == "ən" and pos[0] in "端透定泥來" and pos[2] in "三四" and pos[3] in "庚清青蒸":
        r = "in"
    # the digital text writes a for ə in some characters of the rhyme groups 深 and 臻 (人 lan), which have no an, at
    if pos[3] in "侵眞諄臻文欣魂痕" and r in ("an", "at"):
        r = "ə" + r[1]
    # k, kʰ, ŋ before ɛ have a glide (狗 kiɛu, 恩 ŋiɛn, 克 kiɛt)
    if o in ("k", "kʰ", "ŋ") and r[0] == "ɛ":
        r = "i" + r
    # the book of 1962 has one entering tone; later descriptions give characters with a voiced stop or fricative the light one
    if t == 6 and VOICE.get(pos[0]) == "c" and not kept:
        t = 7
    # an aspirated onset (h too) has 24 and never 45, a plain one 45 and never 24; the dark departing tone after it is 213
    if t == 2 and "ʰ" not in o and o != "h":
        t = 4 if pos[4] in "平入" else 5
    if t == 4 and ("ʰ" in o or o == "h"):
        t = {"去": 5, "上": 5, "平": 2}[pos[4]] if VOICE.get(pos[0]) in ("c", "d") and pos[4] != "入" else 3
    return o, r, t


def pinyin_of(value, votes):
    """Pinyin of a Beijing syllable of the book; the spelling is learned from the characters with one reading."""
    m = re.match(r"^(.*?)([⁰¹²³⁴⁵]+)$", re.sub(r"[.\s]", "", value))
    tone = m and {"55": "1", "35": "2", "214": "3", "51": "4"}.get(m[2].translate(SUP))
    return votes[m[1]].most_common(1)[0][0] + tone if tone and votes.get(m[1]) else None


def mandarin(path):
    """(readings of a character, traditional -> simplified, frequency) of zh.lex."""
    py, t2s, freq, sec = {}, {}, collections.Counter(), ""
    for line in open(path, encoding="utf8"):
        f = line.rstrip("\n").split("\t")
        if f[0].startswith("["):
            sec = f[0]
        elif sec == "[chars]":
            for c in f[1]:
                py.setdefault(c, [f[0]])
        elif sec == "[poly]":
            py[f[0]] = f[1].split()
        elif sec == "[trad]":
            t2s[f[0][0]] = f[0][1]
        elif sec in ("[words]", "[single]") and len(f) > 1:
            for c in f[0]:
                freq[c] += 10 ** (-int(f[1]) / 23.0)
    return py, t2s, freq


def split_pinyin(p):
    """(onset, rime, tone) of a pinyin syllable, the rime with its glide: yan -> ian, wo -> uo, ju -> v, gui -> uei."""
    m = re.match(r"^(zh|ch|sh|[bpmfdtnlgkhjqxrzcsyw]?)(.*?)(\d)$", p)
    i, r = m[1], m[2]
    if i == "y":
        r = "v" + r[1:] if r[0] == "u" else "iou" if r == "ou" else r if r[0] == "i" else "i" + r
    elif i == "w":
        r = r if r == "u" else "u" + r
    elif i in ("j", "q", "x") and r[0] == "u":
        r = "v" + r[1:]
    r = {"ui": "uei", "un": "uen", "iu": "iou"}.get(r, r)
    return "" if i in ("y", "w") else i or "0", r, m[3]


def position(p):
    m = re.fullmatch(r"(.)([開合]?)([一二三四])([ABC]?)(.)([平上去入])", p)
    return m[1], m[2], m[3], m[5].replace("真", "眞"), m[6]


def book_position(s):
    """攝呼等聲韻母 of the book -> (母, 呼, 等, 韻, 聲)."""
    if len(s) != 6:
        return None
    onset = {"襌": "常", "禪": "常", "群": "羣", "牀": "崇", "床": "崇", "照": "章", "穿": "昌", "神": "船", "審": "書", "山": "生", "疏": "生", "喻": "以", "娘": "孃", "非": "幫", "敷": "滂", "奉": "並", "微": "明", "喩": "以", "爲": "云"}.get(s[5], s[5])
    return onset, s[1], s[2], RHYME.get(s[4], s[4]), s[3]


def contexts(part, pos, py, onset=""):
    """Groups of characters that vote on a part of the syllable, widest first."""
    i, r, t = split_pinyin(py)
    if pos is None:
        return [(), *[[("i", i), ("ir", i, r), ("m", py)], [("r", r), ("ir", i, r), ("m", py)], [("t", t), ("t", t, "ʰ" in onset), ("m", py)]][part]]
    on, op, div, rh, tone = pos
    ent = tone == "入"
    v, pl = VOICE.get(on, "?"), PLACE.get(on, "?")
    asp = "ʰ" in onset or onset == "h"
    if part == 0:
        return [(), ("i", i), (pl, v, i), (on, i), (on, div, i), (on, div, i, r), (on, op, div, rh, ent, i), (pos, i), (pos, py)]
    if part == 1:
        return [(), ("r", r), (ent, r), (rh, ent, r), (div, rh, ent, r), (pl, div, rh, ent, r), (on, op, div, rh, ent, r), (pos, r), (pos, py)]
    return [(), ("t", t), (tone,), (tone, v), (tone, v, asp), (tone, v, t, asp), (pos, t)]


class Regular:
    """The regular correspondence of one city: votes of the listed characters, a narrow group weighed against the wider ones."""

    K = 3.0

    def __init__(self, rows):
        self.v = collections.defaultdict(collections.Counter)
        self.seen = collections.Counter()
        self.pair = collections.defaultdict(collections.Counter)
        self.checked = any(s[1][-1] in "tkʔ" for *_, s in rows)
        for pos, py, syl in rows:
            self.add(pos, py, syl, 1)

    def add(self, pos, py, syl, n):
        self.seen[syl[:2]] += n
        i, r, _ = split_pinyin(py)
        self.pair[i, r][syl[:2]] += n
        self.pair[py][syl[:2]] += n
        for p in {pos, None}:
            for part in range(3):
                for c in contexts(part, p, py, syl[0]):
                    self.v[(part, p is None) + c][syl[part]] += n

    def dist(self, part, pos, py, onset=""):
        p = collections.Counter()
        for c in contexts(part, pos, py, onset):
            n = self.v.get((part, pos is None) + c)
            total = sum(n.values()) if n else 0
            if total > 0:
                k = self.K if p else 0
                p = collections.Counter({x: (n[x] + k * p[x]) / (total + k) for x in set(n) | set(p)})
        return p

    def read(self, pos, py):
        on, ri = self.dist(0, pos, py), self.dist(1, pos, py)
        # without a class the Mandarin syllable speaks for onset and rime together
        a, b = (self.pair.get(split_pinyin(py)[:2], {}), self.pair.get(py, {})) if pos is None else ({}, {})
        best = max((s for s, n in self.seen.items() if n > 0), key=lambda s: (2 * b.get(s, 0) + a.get(s, 0), on[s[0]] * ri[s[1]], s))
        t = self.dist(2, pos, py, best[0])
        checked = best[1][-1] in "ptkʔ"
        return best + (max(t, key=lambda x: ((x > 5) == checked or not self.checked, t[x], -x)),)


class Classes:
    """Which Middle Chinese class of a character its Mandarin reading belongs to."""

    def __init__(self, rows):
        self.v = collections.defaultdict(collections.Counter)
        for pos, py, *_ in rows:
            for k, x in self.keys(pos, py):
                self.v[k][x] += 1

    @staticmethod
    def keys(pos, py):
        i, r, t = split_pinyin(py)
        on, op, div, rh, tone = pos
        return [(("i", on, op, div), i), (("r", rh, op, div, tone == "入"), r), (("t", tone, VOICE.get(on)), t)]

    def score(self, pos, py):
        s = 1.0
        for k, x in self.keys(pos, py):
            c = self.v.get(k, {})
            s *= (c.get(x, 0) + 0.1) / (sum(c.values()) + 1) if c else 0.02
        return s

    def best(self, options, py):
        """The class that explains the Mandarin reading best; none when none does (这, 哈: the rhyme dictionary has another word)."""
        p = max(options, key=lambda p: self.score(p, py), default=None) if options else None
        return p if p and self.score(p, py) > 1e-5 else None


def book(path):
    """Entries of the character book: character, class, {variety: [(value, literary)]}."""
    for e in re.finditer(r'<entry char="(.)"><mch>(.*?)</mch>(.*?)</entry>', open(path, encoding="utf8").read(), re.S):
        r = collections.defaultdict(list)
        for m in re.finditer(r'<taxon name="(\w+)".*?<phon>(.*?)</phon><wen>(.*?)</wen>', e[3]):
            r[m[1]].append((m[2], m[3] == "True"))
        yield e[1], book_position(e[2]), r


def load(src, lex):
    py, t2s, freq = mandarin(lex)
    entries = list(book(src + "/beidazihui/raw/doc_edit.xml"))
    votes = collections.defaultdict(collections.Counter)
    for c, _, r in entries:
        s = t2s.get(c, c)
        if len(r["Beijing"]) == 1 and len(py.get(s, [])) == 1:
            votes[re.sub(r"[.\s⁰¹²³⁴⁵]", "", r["Beijing"][0][0])][py[s][0][:-1]] += 1
    gy = collections.defaultdict(list)
    for r in csv.DictReader(open(src + "/guangyun.csv", encoding="utf8")):
        p = position(r["音韻地位"])
        for c in {r["字頭"], t2s.get(r["字頭"], r["字頭"])}:
            if p not in gy[c]:
                gy[c].append(p)
    return py, t2s, freq, entries, votes, gy


def reading(city, value, pos, literary, s):
    return correct(city, syllable(city, value), pos, literary, s in KEPT)


def listed(entries, votes, py, t2s, gy, places=CITY, read=reading):
    """[(character, class, pinyin, {city: [syllables, literary first]})] of the book."""
    def heard(r):
        return list(dict.fromkeys(p for p in (pinyin_of(v, votes) for v, _ in r["Beijing"]) if p))

    out = []
    for c, pos, r in entries:
        s = t2s.get(c, c)
        ps = heard(r)
        own = py.get(s, [])
        # the Mandarin reading of the lexicon this entry belongs to; one that differs in the tone counts, another word does not (么 iau)
        # nor does one that another entry of the character has (校 jiào in 学校 xiào)
        taken = set(own) & {p for d, _, x in entries if t2s.get(d, d) == s and (d, x) != (c, r) for p in heard(x)}
        ps = [p for p in ps if p in own] or [q for q in own if q not in taken and any(q[:-1] == p[:-1] for p in ps)][:1] or ([q for q in own if q not in taken][:1] if len(own) == 1 or not ps else [])
        # the class as the rhyme dictionary has it, when it is the one the book means
        near = [p for p in gy.get(c, []) if pos and p[4] == pos[4] and p[2] == pos[2] and (p[0] == pos[0] or p[3] == pos[3])]
        pos = max(near, key=lambda p: p[0] == pos[0]) if near else pos
        cities = {}
        for city in places:
            x = [(read(city, v, pos, w, s), w) for v, w in r[city]]
            x = [a for a in x if a[0]]
            cities[city] = list(dict.fromkeys(a for a, w in sorted(x, key=lambda a: not a[1])))
        for p in ps:
            out.append((s, c, pos, p, cities))
            if c == "著":  # 着 is its other form
                out += [("着", c, pos, q, cities) for q in py["着"] if q[:-1] == p[:-1]]
    return out


def mend(rows):
    """The rows with the regular onset, rime or tone in place of the slips."""
    # the characters listed for a part have no vote on it, or two of one class would take each other's slip (眉, 霉)
    reg = {c: [Regular([(x[2], x[3], v) for x in rows if x[0] not in slips for v in x[4][c][:1]]) for slips in SLIPS[c]] for c in CITY}
    out = []
    for s, c, pos, p, cities in rows:
        cities = dict(cities)
        for city in CITY:
            if s in OTHER[city] and (s, p) != ("乐", "yue4"):
                cities[city] = [OTHER[city][s]]
            elif cities[city] and any(s in x for x in SLIPS[city]):
                new = list(cities[city][0])
                for i, r in enumerate(reg[city]):
                    if s in SLIPS[city][i]:
                        value, share = r.dist(i, pos, p, new[0]).most_common(1)[0]
                        if share >= 0.5:
                            new[i] = value
                if reg[city][2].seen[tuple(new[:2])] > 0 and (city == "Changsha" or (new[1][-1] in "tkʔ") == (new[2] > 5)):
                    cities[city] = [tuple(new)] + cities[city][1:]
        out.append((s, c, pos, p, cities))
    return out


# Pronouns, demonstratives and particles that are not in the book or have a weak form (tone 0): character, pinyin, Nanchang, Changsha,
# Taiyuan; `-` leaves the reading to the book or the regular correspondence. The forms of Nanchang and Changsha are those of lexibank/beidasinitic
# (CC BY 4.0, Hànyǔ fāngyán cíhuì, Peking University 1964): words 我們 (Changsha), 桌子, 他的, 這個, 那邊, 哪邊, 沒有, 他, 裏, 什麽. 渠 is written for 佢, 她 它 as 他,
# 这 has the word that is said for it, 什 in Taiyuan is 甚, 么 is 麼, of the class of 磨. 们 哪 那 of Nanchang and all of Taiyuan are regular; the particles
# 呢 吗 吧 啊 着 and 们 子 have the regular reading without a tone.
FUNCTION = """
们 men5 mən0 mən0 məŋ0
的 de5 - ti0 -
着 zhe5 =0 =0 =0
这 zhe4 ko3 ko6 tsə4
这 zhei4 ko3 ko6 tsə4
她 ta1 tʰa1 tʰa1 tʰa1
它 ta1 tʰa1 tʰa1 tʰa1
子 zi5 tsɹ̩0 tsɹ̩0 tsɹ̩0
啊 a5 a0 a0 a0
阿 a1 a1 a1 a1
呢 ne5 lɛ0 =0 =0
吗 ma5 =0 =0 =0
吧 ba5 =0 =0 =0
那 na4 la5 la4 na4
那 nei4 la5 la4 na4
哪 na3 la3 la3 -
什 shen2 ɕit6 - səŋ4
冇 mao3 mau5 mau5 -
嗰 ge3 ko0 ko6 -
佢 qu2 tɕʰiɛ2 tɕy2 tɕʰy1
渠 qu2 tɕʰiɛ2 - -
咯 ge1 - ko6 -
么 me5 mo0 mo0 mə0
哩 li1 li0 li0 -
"""


def spell(syl):
    return "".join(map(str, syl))


def main():
    src, lex, out = sys.argv[1:4]
    py, t2s, freq, entries, votes, gy = load(src, lex)
    rows = listed(entries, votes, py, t2s, gy)
    classes = Classes([(x[2], x[3]) for x in rows if x[2]])
    rows = mend(rows)
    reg = {c: Regular([(x[2], x[3], s) for x in rows for s in x[4][c][:1]]) for c in CITY}
    table = {}
    for s, _, pos, p, cities in rows:
        r = [cities[c][0] if cities[c] else reg[c].read(pos, p) for c in CITY]
        table.setdefault((s, p), [spell(x) for x in r])
    known = {s for s, _ in table}
    regular = {}

    def common(c):
        try:
            return len(c.encode("gb2312")) == 2
        except UnicodeEncodeError:
            return False

    for s in sorted(set(py) | set("".join(FUNCTION.split()))):
        if s in known or not common(s):
            continue
        for p in py.get(s, []):
            pos = classes.best(gy.get(s), p)
            regular[s, p] = [spell(reg[c].read(pos, p)) for c in CITY]
    for line in FUNCTION.split("\n"):
        if line:
            s, p, *r = line.split()
            old = table.pop((s, p), None) or regular.pop((s, p), None) or next((v for (c, _), v in table.items() if c == s), None)
            pos = classes.best(gy.get(s), p)
            old = old or [spell(reg[c].read(pos, p)) for c in CITY]
            table[s, p] = [o if x == "-" else o[:-1] + "0" if x == "=0" else x for x, o in zip(r, old)]
    syllables = {}
    # every syllable of the lexicon, so that no character stays without a reading; the neutral tone is 0
    for p in sorted({p for v in py.values() for p in v} | set(re.findall(r"\b[a-z]+[1-5]\b", open(lex, encoding="utf8").read()))):
        r = [spell(reg[c].read(None, p)) for c in CITY]
        syllables[p] = [x[:-1] + "0" for x in r] if p[-1] == "5" else r

    def order(k):
        own = py.get(k[0], [])
        return k[0], own.index(k[1]) if k[1] in own else 99, k[1]

    with open(out, "w", encoding="utf8") as f:
        f.write("# Characters of Nanchang, Changsha and Taiyuan, built by tools/build_sinitic.py (sources and licences: NOTICE).\n")
        f.write("# character, Mandarin reading, the three readings with the number of the tone. First the readings of the book of 1962 with\n# the corrections of the script\n")
        f.write("# after [regular] those derived from the sound correspondences, after [syllable] the most regular reading of a Mandarin syllable.\n")
        for name, t in (("", table), ("[regular]\n", regular)):
            f.write(name)
            for k in sorted(t, key=order):
                f.write("\t".join([*k, *t[k]]) + "\n")
        f.write("[syllable]\n")
        for p, r in syllables.items():
            f.write("\t".join(["*", p, *r]) + "\n")
    print(len(table), "readings of the book,", len(regular), "derived,", len(syllables), "syllables")


if __name__ == "__main__":
    main()
