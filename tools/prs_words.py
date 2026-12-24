# /// script
# requires-python = ">=3.10"
# ///
"""Dari: `prs-read.tsv`, how a word the Persian reading model (fa.g2p) wrote with the vowels of Tehran is read in Kabul.

Tehran has merged ē with ī and ō with ū and changed some short vowels (nevešt, Kabul nawišt). Tajik spelling keeps them apart:
е ē, и/ӣ ī and i, ӯ ō, у ū and u, а a (C. Miller, "Variation in Persian Vowel Systems", Orientalia Suecana 61, 2012, table 7:
Tajik e, u̇ = Kaboli ē, ō). Each Persian word is matched with the Tajik words of the same consonants and the same ā and takes the
vowels of the nearest one. Of words that differ in ē / ī or ō / ū only (дӯст, misspelled дуст) the one twice as frequent wins,
or the one with ē, ō that Urdu has too (میز mēz), else ī, ū (not for the words of SAME). Words Tajik does not have get ē and ō from Urdu.

Urdu: `ur-read.tsv` of this package (CC0 sources, NOTICE). Persian: words of HomoRich-G2P-Persian (CC0), aligned by tools/fa_align.py, without its test sentences. Tajik: the words of the
Tajik web text of HPLT 2.0 (packaging CC0) with their frequencies, counted by tools/tg_words.py. A frequent Tajik word with ē or ō that the
Persian sentences lack is written as Tehran would say it.
A word without a Tajik match that is made of a matched word and another word or an ending (تاجیکستان) has the vowels of that word.
A final ی is ē where Tajik writes the word with -е much more often than with -ӣ and more often than without an ending (вақте, хеле), so
not where it is a noun with the article.

Only names and words read as listed (OWN, SOUNDED) and words whose Dari reading differs from what data/rules/prs.rules makes of the Persian one are written.

usage: uv run tools/prs_words.py HOMORICH_ALIGNED.jsonl tajik-words.tsv ur-read.tsv OUT.tsv [LOG]
"""
import collections
import itertools
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fa_align as F

CYR = {"а": "a", "о": "A", "и": "i", "ӣ": "i", "у": "u", "ӯ": "O", "э": "E", "б": "b", "п": "p", "т": "t", "с": "s", "ҷ": "j", "ч": "C", "ҳ": "h",
       "х": "x", "д": "d", "з": "z", "р": "r", "ж": "Z", "ш": "S", "қ": "q", "ғ": "G", "ф": "f", "к": "k", "г": "g", "л": "l", "м": "m", "н": "n",
       "в": "w", "й": "y", "ъ": "", "ь": "", "ё": "yA", "ю": "yu", "я": "ya"}
LAT = {"ب": "b", "پ": "p", "ت": "t", "س": "s", "ج": "j", "چ": "C", "ه": "h", "خ": "x", "د": "d", "ز": "z", "ر": "r", "ژ": "Z", "ش": "S", "ق": "q",
       "غ": "G", "ف": "f", "ک": "k", "گ": "g", "ل": "l", "م": "m", "ن": "n", "ڤ": "w", "ي": "y", "ء": "", "ٮ": "", "آ": "A", "ٲ": "A", "ې": "I",
       "ۇ": "U", "ۆ": "W", "َ": "a", "ِ": "e", "ُ": "o"}
# cost of a Tajik vowel for a Persian one; ē and ō are not told from ī and ū by the cost but by the weight. W: ow, aw; Y: ey, ay before a consonant
COST = {"a": {"a": 0, "i": 1, "u": 1.2}, "e": {"i": 0, "a": 1, "u": 1.2, "E": 0.2}, "o": {"u": 0, "a": 1, "i": 1.2, "O": 0.2}, "I": {"i": 0, "E": 0},
        "U": {"u": 0, "O": 0}, "W": {"W": 0, "u": 0.3, "O": 0.3}, "Y": {"Y": 0, "i": 0.3, "E": 0.3}, "A": {"A": 0}}
VOW = "aieouIUOEWY"
WRITE = {"a": "َ", "i": "ِ", "u": "ُ", "E": "ے", "O": "ۏ"}
# names of Afghanistan and a few words in plain letters, read as listed whatever the model wrote. The provinces: their Tajik and Uzbek names in
# Wikidata (CC0: Ҳирот, Кундуз, Кунар, Лӯгар, Панҷшер, Нуристон, Самангон, Ҷӯзҷон, Қандаҳор, Ғазнӣ, Gʻoʻr, Hilmand, Лағмон, Зобул, Урӯзгон, Пактико, Бомиён,
# Бағлон, Пактиё); خوست, موتر "car" (موٹر) and شفا as in ur-read.tsv; کلکین "window": Open Pashto-English Dictionary (kilkín, CC BY 4.0);
# دوصد and دویست "200" after دو du; به "to" and the numbers 1, 6, 17, 18 as Tajik writes them: ба, як, шаш, ҳафдаҳ, ҳаждаҳ
OWN = """هرات هِرٲت|کندز کُندُز|کندوز کُندُز|کنر کُنَر|لوگر لۏگَر|پنجشیر پَنجشےر|نورستان نۇرِستٲن|سمنگان سَمَنگٲن|جوزجان جۏزجٲن|قندهار قَندَهٲر|غزنی غَزنې|
غور غۏر|خوست خۏست|هلمند هِلمَند|لغمان لَغمٲن|زابل زٲبُل|ارزگان ءُرۏزگٲن|پکتیکا پَکتِکٲ|بامیان بٲمېيٲن|بغلان بَغلٲن|پکتیا پَکتېيٲ|شفاخانه شِفٲخٲنٮِ|دوصد دُسَد|دویست دُڤېست|موتر مۏتَر|کلکین کِلکېن|
به بَٮ|یک يَک|شش شَش|هفده هَفدَه|هجده هَژدَه|هژده هَژدَه"""
# the same for sounded spellings: Suhayl, e-mail (its first vowel is not the ē of the second), jilaw (Tajik ҷилав)
SOUNDED = "سُهِېل سُهَيل|ءېمېل ءېمےل|جِلۇ جِلۆ|جِلۇتَر جِلۆتَر|جِلۇتَرېن جِلۆتَرېن"
# These keep the vowels of Tehran, where the comparison misleads. Urdu has another word or the name of a Latin letter with the spelling of این "this",
# بودی "you were", سی, ام, ایس, ایف, ایکس, تیتر "title", سرو, میری, تیری, شیری, کیت, or an ē, ō of its own (کیسه, شیره, متون, سموم, نکیر, سینما); a Tajik word of
# other origin or a misspelling is nearer or more frequent (سی 30: се "three", فیل: феъл, سوم: сом, دور dawr: дур, صوت: сут, جوز: ҷуз, مولا: мулло,
# توسعه: тӯса); -īn of آهنگین, میانگین is no part of its own
SAME = set("""ءېن ءّېن ءِءېن ءءېن ءېف ءېم ءېسِ ءېکس بۇدې مُتۇن سېنٲ سېتې سِنېمٲ سېنېمٲ مۇزېک مۇزېکې کېسِه کېسِٮيِ شېرٮِ شېرٲ شېرې شېرېک نَکېر سُمۇم مېلٲن تِکۇن تَکۇن
قۇ بِجۇ کُنسۇل کُنسۇلگَرې سَرۇ کېت مېرې تېرې سېمې تېتر ڤَرشۇ فېلِ سې سۆم سۇم آهَنگېن مېيٲنگېن دۆر دۆرِش دۆرٮ مۆلٲ رۆشَنتَر جۆز جۆزې سۆت تۆسِءٮ""".split())
# ایجاد, ایراد and their derivatives: Arabic ī; Tajik writes every such ī at the start with э
ARABIC_I = re.compile("ءې[جر]ٲد")
# at most one changed short vowel
MAX = 1.3
# -е is the word's ending when it is this much more frequent than the other forms; a Tajik word seen this often is added
END, FREQUENT = 2, 50
LETTERS = re.compile("[^َُِّ]")
SILENT_H = re.compile("(ٮِ|ِٮ)$")
# endings of a word that has no Tajik match, in the sounded spelling of Tehran
ENDINGS = "ې ٲن هٲ ستٲن ِستٲن مَند گَر گٲر دٲر خٲنٮِ ٮِ هٲيې يې گې زٲر نٲک ڤَر َم َش َت تَر تَرېن".split()


def single(r):
    return re.sub(rf"([^{VOW}A])\1", r"\1", r)


def tajik(w):
    r = ""
    for i, c in enumerate(w):
        if c == "е":
            r += "yE" if i == 0 or w[i - 1] in "аоиуӯэеёюяъӣ" else "E"
        elif c not in CYR:
            return None
        else:
            r += CYR[c]
    return single(r)


def skeleton(r):
    return re.sub(f"[{VOW}]", "", r)


def split(r):
    """[(consonant or A, vowel after it)], the first consonant empty for a word that starts with a vowel"""
    out = [["", ""]]
    for c in r:
        if c in VOW:
            out[-1][1] += c
        else:
            out.append([c, ""])
    return out


def match(p, cands, urdu):
    """The vowels of the nearest Tajik reading and its cost, or None. urdu: the long vowels of the word there"""
    found = []
    ps = split(p)
    for t, weight in cands.items():
        c = 0.0
        ts = split(t)
        for (_, a), (_, b) in zip(ps, ts):
            if a == b == "":
                continue
            if len(a) != 1 or b not in COST[a]:
                break
            c += COST[a][b]
        else:
            found.append((c, -weight, tuple(b for _, b in ts)))
    if not found:
        return None, 9.0
    found.sort()
    near = sorted((f for f in found if f[0] < found[0][0] + 0.5), key=lambda f: f[1])
    plain = lambda v: tuple(x.replace("E", "i").replace("O", "u") for x in v)
    want = [x for _, x in ps if x in ("I", "U")]
    fits = [f for f in near if urdu and plain(f[2]) == plain(near[0][2]) and len(want) == len(urdu) and [v for (_, x), v in zip(ps, f[2]) if x in ("I", "U")] == list(urdu)]
    if fits and re.search("[EO]", urdu) and not re.search("[EO]", "".join(near[0][2])):
        near = fits
    elif len(near) > 1 and near[0][1] > 2 * near[1][1]:
        near = [f for f in near if plain(f[2]) == plain(near[0][2])]
        # رسید rasīd he arrived, not rasēd arrive!: the ending of the verb is the rule file's
        last = max(i for i, x in enumerate(near[0][2]) if x)
        if p[-1] in "dm" and len({f[2][:last] for f in near}) == 1:
            near = [f for f in near if f[2][last] == "i"] or near
        elif urdu:
            near = fits or [f for f in near if "E" not in f[2] and "O" not in f[2]] or near
        else:
            near = [f for f in near if "E" not in f[2] and "O" not in f[2]] or near
    return near[0][2], near[0][0]


def urdu_vowels(s):
    """i E u O of the letters و ی of an Urdu word, or None when one is another vowel"""
    r = "".join({"ې": "i", "ے": "E", "ۇ": "u", "ۆ": "O", "ۓ": "?", "ۏ": "?"}.get(c, "") for c in s)
    return None if "?" in r else r


def phones(body):
    """The sounded spelling in one letter a phone, or None"""
    p = "".join(LAT.get(c, "?") for c in body if c != "ّ")
    p = re.sub(r"ey(?![AaeoiuIUW]|$)", "Y", p)
    return None if "?" in p else single(p)


def dari(s, ps, vs):
    """The sounded spelling s with the Tajik vowels vs in place of the Persian ones ps"""
    want = [(a, v) for (_, a), v in zip(ps, vs) if a]
    new, k, i = "", 0, 0
    n = sum(c in "ٲآَُِېۇۆ" for c in s)
    while i < len(s):
        ch = s[i]
        if ch in "َُِېۇۆ":
            a, v = want[k]
            k += 1
            last = i + 1 == len(s)
            if a == "Y":
                new += {"Y": "َي", "i": "ې", "E": "ے"}[v]
                i += 1
            elif ch in "َُِ":
                new += WRITE["i" if v == "E" else "u" if v == "O" else v]
            elif ch == "ۆ":
                # du, tu, xud are short, zānū is long
                new += {"W": "ۆ", "u": "ُ" if s[i - 1] == "خ" or n == 1 or not last else "ۇ", "O": "ۏ"}[v]
            else:
                new += WRITE[v] if v in "EO" else ch
        else:
            new += ch
        i += 1
    return new if k == len(want) else None


def tehran(t):
    """What the Persian model may write for a Tajik word with ē or ō: и and у are short or long"""
    back = {v: k for k, v in LAT.items() if v and v in "bptsjCxdzrZSqGfkglmnwyh"}
    parts = []
    for i, c in enumerate(t):
        if c in back:
            parts.append([back[c]])
        elif c == "A":
            parts.append(["آ" if i == 0 else "ٲ"])
        elif c == "W":
            parts.append(["ۆ"])
        else:
            head = "ء" if i == 0 or t[i - 1] in VOW + "A" else ""
            parts.append([head + x for x in {"a": "َ", "i": "ِې", "u": "ُۇ", "E": "ې", "O": "ۇ"}[c]])
    n = 1
    for x in parts:
        n *= len(x)
    if n > 4:
        return
    for x in itertools.product(*parts):
        s = "".join(x)
        # a final a is written with a silent ه
        yield s[:-1] + "ٮِ" if s.endswith("َ") else s


def main():
    vocab, written = collections.Counter(), collections.defaultdict(collections.Counter)
    for l in open(sys.argv[1], encoding="utf8"):
        r = json.loads(l)
        if r["k"] == 0:
            continue
        t = r["t"]
        for m in re.finditer(r"[^\s.,،؛:!؟?()«»\"\-…‌]+", t):
            a, b = m.span()
            if not all(ch in F.OWN for ch in m[0]) or b - a < 2:
                continue
            own = [("غ" if t[k] == "غ" and r["c"][k] == "q" else F.WRITE_C.get(r["c"][k], "?")) + F.WRITE_V[r["v"][k]] + ("ّ" if r["g"][k] == "1" else "") for k in range(a, b)]
            if own[-1][0] != "ٮ":
                # without the ezafe
                own[-1] = re.sub("(يِ|ِ)(?=ّ?$)", "", own[-1])
            vocab["".join(own)] += 1
            written["".join(own)][m[0]] += 1
    # skeleton -> reading -> how often it is written
    index = collections.defaultdict(collections.Counter)
    tajik_words = dict((w, int(n)) for w, n in (l.rstrip("\n").split("\t") for l in open(sys.argv[2], encoding="utf8")))
    frequent, ends = [], set()
    for w, n in tajik_words.items():
        t = tajik(w)
        if not t:
            continue
        if w.endswith("е") and n > END * max(tajik_words.get(w[:-1] + "ӣ", 0), 0.5 * tajik_words.get(w[:-1], 0)):
            ends.add(t[:-1])
        t = re.sub("E$", "i", t)
        for x in {t, t.replace("aw", "W"), re.sub(r"ay(?![aAeiuEOW]|$)", "Y", t)}:
            index[skeleton(x)][x] += n
        if n >= FREQUENT and re.search("[EO]", t):
            frequent.append(t.replace("aw", "W"))
    urdu = {}
    for l in open(sys.argv[3], encoding="utf8"):
        w, x = l.rstrip("\n").split("\t")[:2]
        urdu[w.replace("ہ", "ه")] = urdu_vowels(x)
    rows, st, left = {}, collections.Counter(), []

    def look(s, n):
        end = SILENT_H.search(s)
        body = s[: end.start()] + "َ" if end and len(LETTERS.findall(s)) > 2 else s
        p = phones(body)
        # و "and" is not ӯ "he"
        if p is None or s == "ءۆ" or s in SAME or ARABIC_I.match(s):
            return
        st["words"] += 1
        ur = next((urdu[w] for w, _ in written[s].most_common() if urdu.get(w)), None)
        v, c = match(p, index.get(skeleton(p), {}), ur)
        if c == 9.0 and ur and [{"i": "ې", "u": "ۇ"}[x.lower().replace("e", "i").replace("o", "u")] for x in ur] == re.findall("[ېۇ]", s):
            it = iter(ur)
            d = re.sub("[ېۇ]", lambda m: {"E": "ے", "O": "ۏ"}.get(next(it), m[0]), s)
            if d.endswith("ے"):
                d = d[:-1] + "ې"
            if d != s:
                rows[s] = (n, d)
                st["Urdu"] += 1
                return
        if v is None or c > MAX:
            left.append((n, s, p, c))
            return
        st["found"] += 1
        d = dari(body, split(p), v)
        if d is None:
            st["not written"] += 1
        else:
            t = "".join(c + x for (c, _), x in zip(split(p), v)).replace("W", "aw").replace("Y", "ay")
            if d.endswith("ې") and t[:-1] in ends:
                d = d[:-1] + "ے"
            rows[s] = (n, d[:-1] + end[0] if body != s else d)

    for s, n in vocab.items():
        if n > 1:
            look(s, n)
    for t in frequent:
        for s in tehran(t):
            if s not in vocab:
                look(s, 0)
                st["Tajik words"] += 1
    long = lambda x: x in rows and re.search("[ےۏ]", rows[x][1])
    for n, s, _, c in left:
        for k in range(3, len(s)):
            a, b = s[:k], s[k:]
            if s[k] in "َُِّ" or not (long(a) and (b in ENDINGS or vocab[b] > 9 and len(LETTERS.findall(b)) > 2) or long(b) and vocab[a] > 9 and len(LETTERS.findall(a)) > 2):
                continue
            if len(LETTERS.findall(a if long(a) else b)) > 2:
                rows[s] = (n, (rows[a][1] if a in rows else a) + (rows[b][1] if b in rows else b))
                st["compounds"] += 1
                break
    with open(sys.argv[4], "w", encoding="utf8") as f:
        f.writelines(f"{s}\t{d}\n" for s, d in sorted({s: d for s, (_, d) in rows.items() if s != d}.items() | dict(w.split() for w in f"{OWN}|{SOUNDED}".replace("\n", "").split("|")).items()))
    print(dict(st), sum(s != d for s, (_, d) in rows.items()), "rows", file=sys.stderr)
    if len(sys.argv) > 5:
        with open(sys.argv[5], "w", encoding="utf8") as f:
            f.writelines(f"{n}\t{s}\t{d}\n" for s, (n, d) in sorted(rows.items(), key=lambda r: -r[1][0]) if s != d)
            f.writelines(f"LEFT\t{n}\t{s}\t{p}\t{dict(index.get(skeleton(p), {}))}\n" for n, s, p, c in sorted(left, reverse=True) if c != 9.0)


if __name__ == "__main__":
    main()
