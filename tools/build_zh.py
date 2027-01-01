#!/usr/bin/env python3
"""Build data/zh.lex, the Mandarin lexicon of src/zh.rs, from permissively licensed sources only.

    uv run tools/build_zh.py SRC_DIR OUT [--stats]

SRC_DIR holds (see NOTICE for the licences):
  unihan/Unihan_Readings.txt                Unicode Character Database (Unicode licence)
  jieba/dict.txt                            jieba word list with counts (MIT)
  slr33/resource_aishell/lexicon.txt        AISHELL-1 lexicon, OpenSLR 33 (Apache-2.0)
  slr18/resource/dict/lexicon.txt           THCHS-30 lexicon, OpenSLR 18 (Apache-2.0)
  McBopomofo/Source/Data/BPMF{Mappings,Base}.txt   McBopomofo phrase readings (MIT)
  OpenCC/data/dictionary/TSCharacters.txt   OpenCC (Apache-2.0)
  a3_dev.tsv                                AISHELL-3 train labels, dev part of our hash split (Apache-2.0)
and packs/zh-neutral.txt, packs/zh-words.tsv (hand-written), packs/zh-ctx.tsv (tools/train_zh_ctx.py).

The reading of a word is the candidate with the best sum of votes of the sources; readings that no source of the
character's modern readings lists are dropped. A word is written with its reading only when it differs from the default
readings of its characters.
"""
import collections
import math
import os
import re
import sys
import unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HAN = re.compile(r"[㐀-鿿豈-﫿\U00020000-\U0003ffff〇]")
TONE = {"̄": 1, "́": 2, "̌": 3, "̀": 4}
MIN_FREQ = 5
MAX_LEN = 8


def han(w):
    return all(HAN.match(c) for c in w)


def num(p):
    """pīn -> pin1 (ü is v, neutral 5)."""
    t, o = 5, ""
    for c in unicodedata.normalize("NFD", p):
        if c in TONE:
            t = TONE[c]
        elif c == "̈":
            o = o[:-1] + "v"
        elif c == "̂":
            pass
        else:
            o += c
    return o + str(t)


def unihan(src):
    r = collections.defaultdict(dict)
    for l in open(f"{src}/unihan/Unihan_Readings.txt", encoding="utf8"):
        if l[0] != "U":
            continue
        a, k, v = l.rstrip("\n").split("\t")
        c = chr(int(a[2:], 16))
        if k == "kMandarin":
            r[c][k] = [num(x) for x in v.split()]
        elif k == "kHanyuPinlu":
            r[c][k] = [(num(x.split("(")[0]), int(x.split("(")[1][:-1])) for x in v.split()]
        elif k in ("kTGHZ2013", "kXHC1983"):
            r[c][k] = [num(y) for x in v.split() for y in x.split(":")[1].split(",")]
    return r


INI = dict(zip("ㄅㄆㄇㄈㄉㄊㄋㄌㄍㄎㄏㄐㄑㄒㄓㄔㄕㄖㄗㄘㄙ", "b p m f d t n l g k h j q x zh ch sh r z c s".split()))
FIN = dict(zip("|ㄚ|ㄛ|ㄜ|ㄝ|ㄞ|ㄟ|ㄠ|ㄡ|ㄢ|ㄣ|ㄤ|ㄥ|ㄦ|ㄧ|ㄧㄚ|ㄧㄛ|ㄧㄝ|ㄧㄞ|ㄧㄠ|ㄧㄡ|ㄧㄢ|ㄧㄣ|ㄧㄤ|ㄧㄥ|ㄨ|ㄨㄚ|ㄨㄛ|ㄨㄞ|ㄨㄟ|ㄨㄢ|ㄨㄣ|ㄨㄤ|ㄨㄥ|ㄩ|ㄩㄝ|ㄩㄢ|ㄩㄣ|ㄩㄥ".split("|"),
                "i a o e ei ai ei ao ou an en ang eng er i ia io ie iai iao iu ian in iang ing u ua uo uai ui uan un uang ong v ve van vn iong".split()))
ZERO = dict(i="yi", ia="ya", io="yo", ie="ye", iai="yai", iao="yao", iu="you", ian="yan", iang="yang", ing="ying", iong="yong", u="wu", ua="wa",
            uo="wo", uai="wai", ui="wei", uan="wan", un="wen", uang="wang", ong="weng", v="yu", ve="yue", van="yuan", vn="yun")
ZERO["in"] = "yin"


def bpmf(s):
    t = 1
    if s[0] == "˙":
        t, s = 5, s[1:]
    if s[-1] in "ˊˇˋ˙":
        t, s = {"ˊ": 2, "ˇ": 3, "ˋ": 4, "˙": 5}[s[-1]], s[:-1]
    ini = INI.get(s[0], "")
    f = FIN[s[1:] if ini else s]
    if ini in ("j", "q", "x") and f[0] == "v":
        f = "u" + f[1:]
    return ini + (f if ini else ZERO.get(f, f)) + str(t)


def phones(i, f):
    """AISHELL / THCHS initial + final -> pinyin."""
    m = re.fullmatch(r"([a-z]+)(\d)", f)
    if not m:
        return None
    f, t = m.groups()
    if f in ("ix", "iy", "iz"):
        f = "i"
    if i in ("aa", "ee", "oo"):
        return f + t
    if i == "ii":
        return {"i": "yi", "in": "yin", "ing": "ying", "iu": "you", "iou": "you"}.get(f, "y" + (f[1:] if f[0] == "i" else f)) + t
    if i == "uu":
        return {"u": "wu", "ui": "wei", "uei": "wei", "un": "wen", "uen": "wen", "ueng": "weng", "ong": "weng"}.get(f, "w" + f[1:]) + t
    if i == "vv":
        return {"v": "yu", "ve": "yue", "van": "yuan", "vn": "yun"}.get(f, f) + t
    if i in ("j", "q", "x") and f[0] == "v":
        f = "u" + f[1:]
    return i + {"iou": "iu", "uei": "ui", "uen": "un"}.get(f, f) + t


def asr_lexicon(path):
    out = collections.OrderedDict()
    for l in open(path, encoding="utf8"):
        t = l.split()
        if not t or not han(t[0]) or len(t) != 1 + 2 * len(t[0]):
            continue
        r = tuple(phones(t[1 + 2 * k], t[2 + 2 * k]) for k in range(len(t[0])))
        if None not in r:
            out.setdefault(t[0], []).append(r)
    return out


def unsandhi(c, p):
    """一 and 不 back to their dictionary tones; a neutral 儿 is the erhua `r5`."""
    if c == "儿" and p == "er5":
        return "r5"
    if c == "一" and p[:-1] == "yi":
        return "yi1"
    if c == "不" and p in ("bu2", "bu3", "bu1"):
        return "bu4"
    return p


# where the table has another reading than the dictionary of the Ministry of Education of Taiwan
TAIWAN_HAND = {"差点": ("cha4", "dian3"), "逮捕": ("dai4", "bu3"), "家伙": ("jia1", "huo3"), "柬埔寨": ("jian3", "pu3", "zhai4"), "数不胜数": ("shu3", "bu4", "sheng1", "shu3"),
    # the reading of Taiwan where packs/zh-words.tsv has the mainland one (checked against the dictionary of the Ministry)
    "光栅": ("guang1", "zha4"), "巷道": ("xiang4", "dao4"), "当月": ("dang1", "yue4"), "扎营": ("zha2", "ying2"), "抹布": ("mo3", "bu4"), "湮灭": ("yin1", "mie4"), "藤蔓": ("teng2", "man4"), "衣甲": ("yi1", "jia3"), "说客": ("shui4", "ke4"), "零散": ("ling2", "san4"), "亟须": ("ji2", "xu1"), "衣草": ("yi1", "cao3"), "粘合": ("zhan1", "he2"), "粘合力": ("zhan1", "he2", "li4")}


# entries of the character table that go: words with these characters have the mainland reading in the table too (参与 yu4, 强劲, 挨打, 什么, 谢谢).
# The many full tones of Taiwan for a light syllable stay (妈妈 ma1, 名字 zi4, 姑娘 niang2, 木头 tou2)
TAIWAN_DROP = [("与", "yu4"), ("劲", "jing4"), ("挨", "ai2"), ("甚", "shen2"), ("什", "shen2"), ("谢", "xie5")]


def taiwan_words(MB, reading, tw, keep):
    """Words that the character table of Taiwan gets wrong. McBopomofo lists all readings of a word in the order of the alphabet: the one the
    table gives, or else the mainland one, is taken when it is among them (教授 jiao4 shou4 beside jiao1 shou4, 种子 zhong3 zi5 beside zi3)."""
    toneless = lambda r: [x[:-1] for x in r]
    for w, rs in sorted({**{w: [r] for w, r in TAIWAN_HAND.items()}, **MB}.items()):
        if w not in reading or len(rs[0]) != len(w) or "r5" in reading[w]:
            continue
        rs = [tuple(unsandhi(c, p) if c in "一不" else p for c, p in zip(w, r)) for r in rs if len(r) == len(w)]
        main = tuple(reading[w])
        table = tuple(tw.get(x, x[1]) for x in zip(w, main))
        r = rs[0] if w in keep else table if table in rs else main if main in rs else rs[0]
        # an ending without tone that the table has with one only (桌子)
        r = TAIWAN_HAND.get(w, r)
        if w not in keep and w not in TAIWAN_HAND and "不" not in w and r != table and [x[:-1] for x in r] == toneless(table) and all(x == y or y[-1] == "5" for x, y in zip(r, table)):
            continue
        if r != table and (w in keep or w in TAIWAN_HAND or toneless(r) == toneless(main)):
            yield w, r


class Seg:
    def __init__(self, freq):
        self.f, self.lt = freq, math.log(sum(freq.values()))

    def cut(self, t):
        n = len(t)
        best, nx = [0.0] * (n + 1), [0] * (n + 1)
        for i in range(n - 1, -1, -1):
            b = None
            for j in range(i + 1, min(n, i + MAX_LEN) + 1):
                f = self.f.get(t[i:j], 0)
                if not f and j > i + 1:
                    continue
                s = math.log(max(f, 0.5)) - self.lt + best[j]
                if b is None or s > b[0]:
                    b = (s, j)
            best[i], nx[i] = b
        o, i = [], 0
        while i < n:
            o.append(t[i:nx[i]])
            i = nx[i]
        return o


def read_a3(path):
    """AISHELL-3 rows as (text, pinyin per character); an erhua syllable (料儿 liaor4) gives its base and `r5`."""
    for l in open(path, encoding="utf8"):
        _, h, p = l.rstrip("\n").split("\t")
        H, P = [], []
        for a, b in zip(h.split(" "), p.split(" ")):
            if len(a) == 2 and a[1] == "儿" and b[-2] == "r":
                H += [a[0], "儿"]
                P += [b[:-2] + b[-1], "r5"]
            elif len(a) == 1:
                H.append(a)
                P.append(b)
            else:
                break
        else:
            yield "".join(H), P


def main():
    src, out = sys.argv[1], sys.argv[2]
    U = unihan(src)
    t2s = {}
    for l in open(f"{src}/OpenCC/data/dictionary/TSCharacters.txt", encoding="utf8"):
        if "\t" in l and l[0] != "#":
            a, b = l.rstrip("\n").split("\t")
            if len(a) == 1:
                t2s[a] = b.split()[0]
    simp = lambda w: "".join(t2s.get(c, c) for c in w)
    forms = collections.defaultdict(set)
    for a, b in t2s.items():
        forms[b].update((a, b))

    freq = {}
    for l in open(f"{src}/jieba/dict.txt", encoding="utf8"):
        w, f, _ = l.split(" ")
        if han(w):
            w = simp(w)
            freq[w] = max(freq.get(w, 0), int(f))
    AL = asr_lexicon(f"{src}/slr33/resource_aishell/lexicon.txt")
    TH = asr_lexicon(f"{src}/slr18/resource/dict/lexicon.txt")
    MB = {}
    for l in open(f"{src}/McBopomofo/Source/Data/BPMFMappings.txt", encoding="utf8"):
        t = l.split()
        if len(t) == len(t[0]) + 1 and han(t[0]) and len(t[0]) > 1:
            try:
                MB.setdefault(simp(t[0]), []).append(tuple("men5" if c == "們" else bpmf(x) for c, x in zip(t[0], t[1:])))
            except KeyError:
                pass
    hand = {}
    p = os.path.join(ROOT, "packs", "zh-words.tsv")
    if os.path.exists(p):
        for l in open(p, encoding="utf8"):
            if l.strip() and l[0] != "#":
                w, r = l.rstrip("\n").split("\t")[:2]
                hand[w] = tuple(r.split())
                assert len(hand[w]) == len(w), l
    neutral = set()
    for l in open(os.path.join(ROOT, "packs", "zh-neutral.txt"), encoding="utf8"):
        if l[0] != "#":
            neutral.update(l.split())

    for w in list(AL) + list(TH) + list(MB) + list(hand) + list(neutral):
        if 1 < len(w) <= MAX_LEN:
            freq.setdefault(w, 1)

    # --- AISHELL-3: readings per character and per segmented word
    seg = Seg(freq)
    modern = collections.defaultdict(set)
    for c, u in U.items():
        s = [a for a, _ in u.get("kHanyuPinlu", [])] + u.get("kTGHZ2013", []) + u.get("kXHC1983", []) + u.get("kMandarin", [])[:1]
        modern[c].update(s)
    for c, v in {"着": ["zhe5", "zhuo2", "zhao2", "zhao1"], "么": ["me5"], "吗": ["ma5"], "谁": ["shei2", "shui2"], "儿": ["er2", "er5"], "们": ["men5"]}.items():
        modern[c].update(v)
    cchar, cword, csingle = (collections.defaultdict(collections.Counter) for _ in range(3))
    for s, p in read_a3(f"{src}/../a3_dev.tsv"):
        p = [unsandhi(c, x) for c, x in zip(s, p)]
        for i in range(len(p) - 1, -1, -1):  # third-tone sandhi undone where only the third tone is a reading
            if p[i][-1] == "2" and i + 1 < len(p) and p[i + 1][-1] in "23" and p[i] not in modern[s[i]] and p[i][:-1] + "3" in modern[s[i]]:
                p[i] = p[i][:-1] + "3"
        k = 0
        for w in seg.cut(s):
            r = tuple(p[k : k + len(w)])
            k += len(w)
            if len(w) == 1:
                csingle[w][r[0]] += 1
            else:
                cword[w][r] += 1
            for c, x in zip(w, r):
                cchar[c][x] += 1

    # readings of each character in the words of the two ASR lexicons, weighted by the word counts
    cdict = collections.defaultdict(collections.Counter)
    for lex in (AL, TH):
        for w, rs in lex.items():
            for r in rs:
                for c, x in zip(w, r):
                    x = unsandhi(c, x)
                    if x in modern[c] and len(w) > 1:
                        cdict[c][x] += math.log(2 + freq.get(w, 0)) / len(rs)

    # --- default reading of each character: inside words, weighted by the counts of the sources
    default, reads = {}, {}
    for c in set(U) | set(cchar):
        u = U.get(c, {})
        sc = collections.Counter()
        pl = u.get("kHanyuPinlu", [])
        tot = sum(n for _, n in pl) or 1
        for r, n in pl:
            sc[r] += n / tot
        tot = sum(cchar[c].values()) if c in cchar else 0
        if tot >= 5:
            for r, n in cchar[c].items():
                if r in modern[c]:
                    sc[r] += 2 * n / tot
        tot = sum(cdict[c].values()) if c in cdict else 0
        for r, n in cdict[c].items() if tot else ():
            sc[r] += 1.5 * n / tot
        for k in ("kMandarin", "kTGHZ2013", "kXHC1983"):
            for r in u.get(k, [])[:1]:
                sc[r] += 0.4
        if not sc:
            continue
        default[c] = sc.most_common(1)[0][0]
        reads[c] = [r for r, _ in sc.most_common()] + [r for r in sorted(modern[c]) if r not in sc]
    default["儿"] = "er2"
    for w, r in hand.items():
        if len(w) == 1:
            default[w] = r[0]

    # --- word readings
    def clean(w, r):
        r = [unsandhi(c, x) for c, x in zip(w, r)]
        for i, (c, x) in enumerate(zip(w, r)):
            if x[-1] == "2" and x not in modern[c] and x[:-1] + "3" in modern[c]:
                r[i] = x[:-1] + "3"  # third-tone sandhi written into the source
        return tuple(r)

    def valid(w, r):
        return sum(x not in modern[c] and x[-1] != "5" and bool(modern[c]) for c, x in zip(w, r))

    def pick(w):
        if w in hand:
            return hand[w]
        v = collections.Counter()
        for k, r in enumerate(dict.fromkeys(clean(w, r) for r in AL.get(w, []))):
            v[r] += 2.0 - 0.1 * k
        for k, r in enumerate(dict.fromkeys(clean(w, r) for r in TH.get(w, []))):
            v[r] += 1.5 - 0.1 * k
        for k, r in enumerate(dict.fromkeys(clean(w, r) for r in MB.get(w, []))):
            # the only reading McBopomofo has, equal to the other source but for the ordinary reading of a character
            # where that one has a rare one (小食 si4): the other source is wrong (it was made by machine)
            a = max(v, key=v.get, default=None)
            sure = a and len(MB[w]) == 1 and r != a and all(x == y or (x == default.get(c) and y[-1] != "5" and cdict[c][y] < 0.1 * sum(cdict[c].values())) for c, x, y in zip(w, r, a))
            v[r] += (2.2 if sure else 1.2) - 0.1 * k
        tot = sum(cword[w].values()) if w in cword else 0
        for r, n in (cword[w].items() if tot else ()):
            if valid(w, r) == 0 and n >= 2:
                v[r] += min(3.0, math.log2(1 + n)) * n / tot
        for r in v:
            v[r] -= 2.5 * valid(w, r)
            # a neutral last syllable counts for the full-tone form as well: the list below decides on it
            for q in v:
                if q != r and all(a == b or (a[-1] == "5" or b[-1] == "5") for a, b in zip(q, r)):
                    v[r] += 0.001
            v[r] += 0.05 * sum(x == default.get(c) for c, x in zip(w, r))
        if not v:
            return None
        r = max(v, key=lambda x: (round(v[x], 6), x))
        return r if v[r] > 0 else None

    def compose0(w):
        return pick(w) or tuple(default.get(c, "?") for c in w)

    SUFFIX = {"们": "men5", "子": "zi5", "头": "tou5", "么": "me5", "的": "de5", "了": "le5"}
    read = {}
    for w in freq:
        if len(w) < 2:
            continue
        r = pick(w)
        if w[-1] == "儿" and w not in hand and (not r or not any(x[-1] == "er2" for x in AL.get(w, []) + TH.get(w, []) + [y for y in cword[w] if cword[w][y] > 1])):
            # erhua unless a mainland source reads 儿 as a syllable (女儿, 婴儿)
            r = (r[:-1] if r else tuple(compose0(w[:-1]))) + ("r5",)
        if r:
            r = list(r)
            if w in neutral and w not in hand:
                r[-1] = SUFFIX.get(w[-1]) or default_base(reads, w[-1], r[-1])
            read[w] = tuple(r)
    # words that contain a neutral-tone word at their end or start keep its neutral syllable (好朋友, 朋友圈)
    for w, r in read.items():
        if w in neutral or w in hand:
            continue
        r = list(r)
        for n in range(2, len(w)):
            for a in range(0, len(w) - n + 1):
                x = w[a : a + n]
                if x in neutral and x in read and all(p == q or q[-1] == "5" for p, q in zip(r[a : a + n], read[x])) and (a + n == len(w) or n > 2 or x[-1] in "们么子"):
                    r[a : a + n] = read[x]
        read[w] = tuple(r)

    # words no dictionary has: composed of the longest known parts
    def compose(w):
        r, i = [], 0
        while i < len(w):
            for j in range(len(w), i, -1):
                if j - i > 1 and w[i:j] in read:
                    r += read[w[i:j]]
                    i = j
                    break
            else:
                r.append(default.get(w[i], "?"))
                i += 1
        return tuple(r)

    single = {}
    for c, k in csingle.items():
        t = sum(k.values())
        b = [(n, r) for r, n in k.items() if r in modern[c] or r[-1] == "5"]
        if t >= 8 and b and max(b)[1] != default.get(c):
            single[c] = max(b)[1]
    for w, r in hand.items():
        if len(w) == 1:
            single[w] = r[0]

    # --- write
    vocab = {}
    for w, f in freq.items():
        if len(w) == 1 or len(w) > MAX_LEN or not all(c in default for c in w):
            continue
        r = read.get(w)
        d = tuple(default[c] for c in w)
        c = compose(w)
        # kept: frequent words (word boundaries), and words whose reading the parts do not give
        if f >= MIN_FREQ or (r and r != c) or w in neutral or w in hand:
            vocab[w] = (f, r or c, r is not None, d)
    lt = math.log(sum(freq.values()))
    n_read = 0
    with open(out, "w", encoding="utf8") as o:
        o.write("# polyg2p Mandarin lexicon, built by tools/build_zh.py (sources and licences: NOTICE)\n")
        by = collections.defaultdict(list)
        for c, r in sorted(default.items()):
            by[r].append(c)
        o.write("[chars]\n")
        for r in sorted(by):
            o.write(f"{r}\t{''.join(by[r])}\n")
        o.write("[single]\n")
        for c in sorted(set(single) | {w for w in freq if len(w) == 1 and freq[w] > 1}):
            if c in default:
                k = round((lt - math.log(max(freq.get(c, 1), 1))) * 10)
                o.write(f"{c}\t{k}" + (f"\t{single[c]}" if c in single else "") + "\n")
        counted = {c for c in set(single) | {w for w in freq if len(w) == 1 and freq[w] > 1} if c in default}
        poly = {}
        o.write("[poly]\n")
        for c in sorted(cchar):
            t = sum(cchar[c].values())
            rs = [r for r, n in cchar[c].most_common() if (r in modern[c] or r[-1] == "5") and (n >= 3 and n / t >= 0.002)]
            for r in reads.get(c, []):
                if r not in rs and r in modern[c] and any(x == r for x in dict(U[c].get("kHanyuPinlu", []))):
                    rs.append(r)
            if len(rs) > 1:
                o.write(f"{c}\t{' '.join(rs)}\n")
                poly[c] = rs[0]
        o.write("[trad]\n")
        for a in sorted(set(t2s) | set(t2s.values())):
            s = t2s.get(a, a)
            own = list(reads.get(a, []))
            if a == "誰":
                own = ["shei2", "shui2"]
            if a not in U or a != s and s not in default:
                continue
            # the readings of this form where they are fewer than those of the simplified character; for a character
            # that is its own simplified form (只, beside 隻) they hold in traditional text
            allr = {r for x in forms[s] for r in reads.get(x, [])}
            lim = f"\t{' '.join(own)}" if own and allr - set(own) else ""
            if a != s or lim:
                o.write(f"{a}{s}{lim}\n")
        o.write("[ctx]\n")
        o.writelines(l for l in open(f"{ROOT}/packs/zh-ctx.tsv", encoding="utf8") if l[0] != "#")
        o.write("[words]\n")
        # traditional text writes the particle 着 as 著 (看著, 接著)
        for w in [w for w in vocab if "着" in w and w.replace("着", "著") not in vocab]:
            f, r, known, _ = vocab[w]
            v = w.replace("着", "著")
            vocab[v] = (f, r, known, tuple(default[c] for c in v))
        for w in sorted(vocab):
            f, r, known, d = vocab[w]
            k = round((lt - math.log(max(f, 1))) * 10)
            if r != d:
                n_read += 1
                o.write(f"{w}\t{k}\t{' '.join(r)}\n")
            else:
                o.write(f"{w}\t{k}\n")
        # Taiwan: which reading McBopomofo gives a character where the mainland one is `r` (期 qi1 -> qi2), when it does so
        # in four words out of five, then the words that this table gets wrong
        pair = collections.defaultdict(collections.Counter)
        for w, rs in MB.items():
            if w in vocab and len(rs[0]) == len(w):
                for c, a, b in zip(w, vocab[w][1], rs[0]):
                    pair[c, a][b] += math.log(2 + vocab[w][0])
        tw = {}
        for (c, a), n in pair.items():
            b, k = n.most_common(1)[0]
            if b != a and k >= 0.8 * sum(n.values()) and (len(n) > 1 or k > 5) and a != "r5":
                tw[c, a] = b
        # by hand: 俄 e4 in every word (Wiktionary: standard in Taiwan), the lexicon has it in some only
        tw["俄", "e2"] = "e4"
        # rare or bookish readings that the table lists first (怎 ze3, 么 mo5)
        for k in [("怎", "zen3"), ("么", "me5"), ("午", "wu5"), ("亲", "qing4"), ("杳", "yao3")]:
            tw.pop(k, None)
        for x in TAIWAN_DROP:
            tw.pop(x, None)
        # a word whose sounds and not only tones differ counts only from this list: the table also puts rare readings first (大家 da4 gu1, 五行 wu3 hang2)
        keep = set("说服 说服力 露出 崭露头角 初露头角 削弱 削减 削发 削平 削价 削足适履 混淆 混淆视听 混淆不清 混淆是非 脉冲 诊脉 来龙去脉 阿弥陀佛 喀麦隆 喀布尔 新喀里多尼亚 巴尔喀什 馄饨 天秤座 干隆 干坤 扭转干坤 里长 车长 大都 塞北 塞纳河 苜蓿 玳瑁 咖哩 法国 法国人 法语 法文 播放 播出 头发 一会 尽快 载入 品行 德行 吐血 一匹 马匹 高丽 讽刺 嘲讽 讥讽 值得 使得 舍得".split())
        toneless = lambda r: [x[:-1] for x in r]
        o.write("[tw]\n")
        for (c, a), b in sorted(tw.items()):
            o.write(f"{c}\t{a} {b}\n")
        n_tw = 0
        # The readings that are compared with McBopomofo: the word's own; without one, the first of `[poly]` for each character. A word
        # with a character that has one reading only (no line in `[poly]`, a count in `[single]`) is left to the table of characters.
        def compared(w):
            _, r, _, d = vocab[w]
            return r if r != d else tuple(poly.get(c) or ("?" if c in counted else x) for c, x in zip(w, d))

        for w, r in taiwan_words(MB, {w: compared(w) for w in vocab}, tw, keep):
            n_tw += 1
            o.write(f"{w}\t{' '.join(r)}\n")
    print(len(tw), "characters and", n_tw, "words read differently in Taiwan", file=sys.stderr)
    print(len(default), "characters,", len(vocab), "words,", n_read, "with a reading,", os.path.getsize(out), "bytes", file=sys.stderr)


def default_base(reads, c, r):
    """The neutral-tone form of the reading `r`."""
    return r[:-1] + "5"


if __name__ == "__main__":
    main()
