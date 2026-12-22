# /// script
# requires-python = ">=3.10"
# ///
"""Persian: align unvowelled text with its phonemes, one label per letter, for the reading tagger (src/fa.rs).

In:  TSV with the sentence and its phonemes in the notation of HomoRich (CC0,
     huggingface.co/datasets/MahtaFetrat/HomoRich-G2P-Persian): A a e o i u, S C Z q x y j v, ? for the glottal stop.
Out: jsonl rows {"t": text, "c": [own reading of each character], "v": [vowel after it], "g": "0/1 doubled", "k": sha256 bucket}

A letter's label has three parts: what the letter itself is read as (`و` v / u / o / ow / silent), the short vowel that
follows it and is not written (a e o, `ye` for the ezafe after a silent ه), and whether the consonant is doubled.
Sentences that do not align, or have digits or Latin letters, are left out.

usage: uv run tools/fa_align.py homorich.tsv out.jsonl [--jobs 6]
"""
import argparse
import collections
import hashlib
import json
import multiprocessing as mp
import re
import unicodedata

ZWNJ = "‌"
CONS = {
    "ب": "b", "پ": "p", "ت": "t", "ث": "s", "ج": "j", "چ": "C", "ح": "h", "خ": "x", "د": "d", "ذ": "z", "ر": "r", "ز": "z",
    "ژ": "Z", "س": "s", "ش": "S", "ص": "s", "ض": "z", "ط": "t", "ظ": "z", "ع": "?", "غ": "q", "ف": "f", "ق": "q", "ک": "k",
    "گ": "g", "ل": "l", "م": "m", "ن": "n",
}
# letter -> its possible own readings with a cost
OWN = {k: [(v, 0)] for k, v in CONS.items()}
OWN["ع"] = [("?", 0), ("", 1)]
OWN["ن"] = [("n", 0), ("m", 1.5)]
OWN["ت"] = [("t", 0), ("", 3)]
OWN["د"] = [("d", 0), ("", 3)]
OWN["ل"] = [("l", 0), ("", 3)]
OWN["ا"] = [("A", 0), ("?", 0), ("", 0.5), ("an", 1), ("?A", 1.5)]
OWN["آ"] = [("?A", 0), ("A", 0.5)]
OWN["أ"] = [("?", 0), ("", 2), ("A", 2)]
OWN["ؤ"] = [("?", 0), ("?u", 1), ("?o", 1), ("o", 1.5), ("v", 2)]
OWN["ئ"] = [("?", 0), ("y", 1), ("?i", 1), ("i", 2), ("", 2)]
OWN["ء"] = [("?", 0), ("", 0.5)]
OWN["و"] = [("u", 0), ("v", 0), ("o", 0.3), ("ow", 0.3), ("ov", 0.5), ("", 1), ("?o", 1), ("?u", 2), ("uv", 1), ("uy", 3)]
OWN["ی"] = [("i", 0), ("y", 0), ("iy", 0.3), ("A", 1), ("", 1.5), ("?i", 1.5), ("yi", 1.2)]
OWN["ه"] = [("h", 0), ("", 0.4)]
VOW = [("", 0), ("a", 0.1), ("e", 0.1), ("o", 0.1), ("ye", 0.8)]
# what the model writes for each reading: the sounded spelling that data/rules/fa.rules reads
WRITE_C = {"": "ٮ", "?": "ء", "?A": "آ", "?i": "ءې", "?o": "ءۆ", "?u": "ءۇ", "A": "ٲ", "an": "ٱ", "i": "ې", "iy": "ېي", "yi": "يې", "y": "ي",
           "u": "ۇ", "uv": "ۇڤ", "uy": "ۇي", "o": "ۆ", "ov": "ۆڤ", "ow": "ۆ", "v": "ڤ", "b": "ب", "p": "پ", "t": "ت", "s": "س", "j": "ج", "C": "چ",
           "h": "ه", "x": "خ", "d": "د", "z": "ز", "r": "ر", "Z": "ژ", "S": "ش", "q": "ق", "f": "ف", "k": "ک", "g": "گ", "l": "ل", "m": "م", "n": "ن"}
WRITE_V = {"": "", "a": "َ", "e": "ِ", "o": "ُ", "ye": "يِ"}
MARKS = re.compile("[ً-ْٰـٕٖٔ]")


def norm(s):
    s = unicodedata.normalize("NFC", s).replace("ۀ", "ه" + ZWNJ + "ی").replace("هٔ", "ه" + ZWNJ + "ی")
    s = s.translate({0x64A: "ی", 0x649: "ی", 0x643: "ک", 0x629: "ت", 0x625: "ا", 0x671: "ا", 0x6C1: "ه", 0x6BE: "ه", 0xAD: ZWNJ, 0x200F: None, 0x200E: None, 0x200B: None, 0xFEFF: None, 0xA0: " ", 0x6CC: "ی"})
    s = MARKS.sub("", s)
    s = re.sub(f" *{ZWNJ}+ *", ZWNJ, s)
    return re.sub(r"\s+", " ", s).strip()


def align(t, p):
    """The labels of the letters of t for the phones p (both without spaces at the ends), or None."""
    # state: position in p -> (cost, back)
    st = {0: (0.0, None)}
    trail = []
    n = len(p)
    for ch in t:
        new = {}
        own = OWN.get(ch)
        for pos, (cost, _) in st.items():
            if own is None:
                q = pos
                if ch == " " and q < n and p[q] == " ":
                    q += 1
                    c = cost
                else:
                    c = cost + (0.2 if ch == " " else 0)
                if q not in new or new[q][0] > c:
                    new[q] = (c, (pos, "", "", 0))
                continue
            starts = [(pos, cost)]
            if pos < n and p[pos] == " ":
                starts.append((pos + 1, cost + 1.0))
            for s, c0 in starts:
                for r, rc in own:
                    if not p.startswith(r, s):
                        continue
                    e = s + len(r)
                    gems = [(e, 0, 0.0)]
                    if r and r[-1] not in "Aaeiou" and e < n and p[e] == r[-1]:
                        gems.append((e + 1, 1, 0.1))
                    for e2, g, gc in gems:
                        for v, vc in VOW:
                            if v and not p.startswith(v, e2):
                                continue
                            q = e2 + len(v)
                            c = c0 + rc + gc + vc
                            if v and r and r[-1] in "Aaeiou" and v != "ye":
                                c += 1.5
                            if v and not r and ch in "وی":
                                c += 0.7
                            if q not in new or new[q][0] > c:
                                new[q] = (c, (pos, r, v, g))
        if not new:
            return None
        if len(new) > 40:
            new = dict(sorted(new.items(), key=lambda x: x[1][0])[:40])
        trail.append(new)
        st = new
    if n not in st:
        return None
    out, pos = [], n
    for new in reversed(trail):
        c, (prev, r, v, g) = new[pos]
        out.append((r, v, g))
        pos = prev
    return out[::-1], st[n][0]


_cache = {}


def cached(w, p):
    k = (w, p)
    if k not in _cache:
        if len(_cache) > 400000:
            _cache.clear()
        _cache[k] = align(w, p)
    return _cache[k]


def do(line):
    r = do1(line)
    if r[1] == "no alignment" and re.search("[sgzc]h", line):
        # a part of the data writes sh gh zh ch for S q Z C
        c = line.split("\t")
        for x, y in (("sh", "S"), ("gh", "q"), ("zh", "Z"), ("ch", "C")):
            c[1] = c[1].replace(x, y)
        r = do1("\t".join(c))
    return r


def do1(line):
    if line.split("\t")[0].rstrip().endswith(("؟", "?")):
        # the question mark at the end of the phones is not a glottal stop
        c = line.split("\t")
        c[1:2] = [x.rstrip(" ").removesuffix("?") for x in c[1:2]]
        line = "\t".join(c)
    c = line.rstrip("\n").split("\t")
    if len(c) < 2 or not c[1]:
        return None, "empty"
    t = norm(c[0])
    if re.search(r"[0-9A-Za-z۰-۹٠-٩]", t):
        return None, "digit/latin"
    p = re.sub(r"[^AaeiouSCZqxyjvbptsdzfkgrlmnh? w]", "", c[1].replace("w", "v").replace("`", "?").replace("'", "?"))
    p = re.sub(r"\s+", " ", p).strip()
    tw, pw = t.split(" "), p.split(" ")
    lab = None
    # punctuation standing alone has no phones
    real = [w for w in tw if any(ch in OWN for ch in w)]
    if len(real) == len(pw):
        lab, k = [], 0
        for w in tw:
            if any(ch in OWN for ch in w):
                r = cached(w, pw[k])
                k += 1
                if r is None:
                    lab = None
                    break
                lab += r[0]
            else:
                lab += [("", "", 0)] * len(w)
            lab.append(("", "", 0))
        if lab is not None:
            lab.pop()
    if lab is None:
        r = align(t, p)
        if r is None or r[1] > 0.6 * len(t):
            return None, "no alignment"
        lab = r[0]
    k = int(hashlib.sha256(t.encode()).hexdigest(), 16) % 5
    return json.dumps({"t": t, "c": [x[0] for x in lab], "v": [x[1] for x in lab], "g": "".join(str(x[2]) for x in lab), "k": k, "hw": c[2] if len(c) > 2 else "", "hp": c[3] if len(c) > 3 else "", "src": c[4] if len(c) > 4 else ""}, ensure_ascii=False), "ok"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("inp")
    ap.add_argument("out")
    ap.add_argument("--jobs", type=int, default=5)
    ap.add_argument("--fails")
    a = ap.parse_args()
    st = collections.Counter()
    lines = open(a.inp, encoding="utf8").readlines()
    ff = open(a.fails, "w", encoding="utf8") if a.fails else None
    with mp.Pool(a.jobs) as pool, open(a.out, "w", encoding="utf8") as f:
        for l, (r, why) in zip(lines, pool.imap(do, lines, chunksize=500)):
            st[why] += 1
            if r:
                f.write(r + "\n")
            elif ff:
                ff.write(why + "\t" + l)
    print(dict(st))


if __name__ == "__main__":
    main()
