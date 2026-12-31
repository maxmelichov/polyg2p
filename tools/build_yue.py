#!/usr/bin/env python3
"""Build data/yue.lex, the Cantonese lexicon of src/yue.rs (same format as zh.lex, readings in Jyutping).

    uv run tools/build_yue.py SRC_DIR OUT

SRC_DIR holds (licences in NOTICE):
  rcu/{char,word,fixed_expressions,phrase_fragment,proper_nouns}.csv   rime-cantonese-upstream (CC BY 4.0)
  rime-cantonese-repo/essay-cantonese.txt                              word counts of rime-cantonese (CC BY 4.0)
  ToJyutping/src/ToJyutping/trie.txt                                   ToJyutping (BSD-2-Clause)
  hkcancor/*.cha                                                       HKCanCor (CC BY 4.0): counts of spoken readings,
                                                                       only the files of the dev part of our hash split
  unihan/Unihan_Readings.txt                                           kCantonese, for characters without a reading above
  OpenCC/data/dictionary/TSCharacters.txt                              OpenCC (Apache-2.0)
Keys are simplified characters: the engine maps its input the same way.
"""
import collections
import csv
import glob
import hashlib
import math
import os
import re
import sys

HAN = re.compile(r"[㐀-鿿豈-﫿\U00020000-\U0003ffff〇]")
SYL = re.compile(r"[a-z]+[1-6]")
MAX_LEN = 8

# simplified form and reading: 咁樣 "this way", 左邊 右邊, 會見到 "will see", and words whose reading the sources get wrong
HAND = """咁样 gam2 joeng2,左边 zo2 bin1,右边 jau6 bin1,会见到 wui5 gin3 dou2,全名 cyun4 ming4,诽谤 fei2 pong3,上将 soeng6 zoeng3,
操守 cou3 sau2,丧志 song3 zi3,挖苦 waat3 fu2,相救 soeng1 gau3,驯良 seon4 loeng4,肃贪倡廉 suk1 taam1 coeng3 lim4,节省 zit3 saang2,
直上 zik6 soeng5,想话 soeng2 waa6""".replace("\n", "")


def han(w):
    return bool(w) and all(HAN.match(c) for c in w)


def bucket(name):
    return int(hashlib.sha256(name.encode()).hexdigest(), 16) % 5


def hkcancor(files):
    """(words, Jyutping of the word) of every token."""
    for f in files:
        t = re.sub(r"\x15[^\x15]*\x15", "", open(f, encoding="utf8").read()).replace("\n\t", " ")
        lines = t.split("\n")
        for a, b in zip(lines, lines[1:]):
            if a.startswith("*") and b.startswith("%mor:"):
                w = [x for x in a.split("\t", 1)[1].split() if not re.fullmatch(r"\W+", x)]
                m = [x.split("|", 1)[1] for x in b.split("\t", 1)[1].split() if "|" in x]
                if len(w) == len(m):
                    yield [(x, SYL.findall(y)) for x, y in zip(w, m)]


ONSET = ["", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "ng", "gw", "kw", "w", "h", "z", "c", "s", "j"]
NUCLEUS = ["aa", "a", "e", "i", "o", "u"]
CODA = ["", "i", "u", "m", "n", "ng", "p", "t", "k"]
RHYME = ["oe", "oen", "oeng", "oet", "oek", "eoi", "eon", "eot", "yu", "yun", "yut", "m", "ng"]


def tojyutping(path):
    """The readings of ToJyutping's trie (BSD-2-Clause): a character `{`-nested tree, two characters per syllable."""
    s = open(path, encoding="utf8").read()

    def syl(x):
        o, r, t = x // 402, (x % 402) // 6, x % 6
        return ONSET[o] + (RHYME[r - 54] if r >= 54 else NUCLEUS[r // 9] + CODA[r % 9]) + str(t + 1)

    stack, i = [""], 1
    while stack and i < len(s):
        k = stack[-1]
        while ord(s[i]) >= 256:
            k += s[i]
            i += 1
        rs = []
        while ord(s[i]) < 123:
            r, n = [], 0
            while n < len(k):
                r.append(syl((ord(s[i]) - 33) * 90 + ord(s[i + 1]) - 33))
                i += 2
                if s[i] == "~":
                    i += 1
                else:
                    n += 1
            rs.append(r)
        if rs:
            yield k, [r for r in rs if len(r) == len(k)]
        if s[i] == "{":
            stack.append(k)
            i += 1
        elif s[i] == "}":
            stack.pop()
            i += 1


def main():
    src, out = sys.argv[1], sys.argv[2]
    t2s = {}
    for l in open(f"{src}/OpenCC/data/dictionary/TSCharacters.txt", encoding="utf8"):
        if "\t" in l and l[0] != "#":
            a, b = l.rstrip("\n").split("\t")
            if len(a) == 1:
                t2s[a] = b.split()[0]
    # Hong Kong forms (衞, 舖, 枱) read as their standard ones
    for l in open(f"{src}/OpenCC/data/dictionary/HKVariants.txt", encoding="utf8"):
        a, _, b = l.rstrip("\n").partition("\t")
        for x in b.split():
            if len(a) == 1 and x != a and x not in t2s:
                t2s[x] = t2s.get(a, a)
    t2s.update({"裏": "里", "衞": "卫", "舖": "铺", "枱": "台"})
    for c in "哋着喺嘅咗嚟佢冇唔嗰啲":
        t2s.pop(c, None)
    simp = lambda w: "".join(t2s.get(c, c) for c in w)

    # --- characters: the default reading of every character form, then per simplified key
    RANK = {"預設": 4.0, "常用": 2.0, "": 1.0, "罕見": 0.3, "棄用": 0.0}
    chars = collections.defaultdict(dict)
    for r in csv.DictReader(open(f"{src}/rcu/char.csv", encoding="utf8")):
        if SYL.fullmatch(r["jyutping"]) and len(r["char"]) == 1:
            chars[r["char"]][r["jyutping"]] = max(RANK.get(r["pron_rank"], 1.0), chars[r["char"]].get(r["jyutping"], 0))
    for l in open(f"{src}/unihan/Unihan_Readings.txt", encoding="utf8"):
        if "\tkCantonese\t" in l:
            a, _, v = l.rstrip("\n").split("\t")
            c = chr(int(a[2:], 16))
            if c not in chars:
                for k, x in enumerate(v.split()):
                    if SYL.fullmatch(x):
                        chars[c][x] = 4.0 - k

    form_reads = {c: dict(r) for c, r in chars.items()}  # of the traditional forms, before the simplified ones of the trie
    trie = [(k, r) for k, r in tojyutping(f"{src}/ToJyutping/src/ToJyutping/trie.txt") if han(k)]
    for k, r in trie:
        if len(k) == 1:
            for n, x in enumerate(r[:4]):
                chars[k][x[0]] = chars[k].get(x[0], 0) + (4.0 if n == 0 else 1.0 / n)

    freq = collections.Counter()
    charfreq = collections.Counter()
    for l in open(f"{src}/rime-cantonese-repo/essay-cantonese.txt", encoding="utf8"):
        w, n = l.rstrip("\n").split("\t")
        if han(w):
            freq[simp(w)] += int(n)
            if len(w) == 1:
                charfreq[w] += int(n)

    words = collections.defaultdict(collections.Counter)
    for f, base in (("word", 3.0), ("fixed_expressions", 2.0), ("phrase_fragment", 1.5), ("proper_nouns", 2.0)):
        for r in csv.DictReader(open(f"{src}/rcu/{f}.csv", encoding="utf8")):
            for w, j in ((r["char"], r["jyutping"]),) if "，" not in r["char"] else ((r["char"].replace("，", ""), r["jyutping"].replace(",", "")),):
                j = tuple(j.split())
                if han(w) and len(j) == len(w) and all(SYL.fullmatch(x) for x in j):
                    k = simp(w)
                    # earlier rows of a word come first in the source
                    words[k][j] += base - 0.1 * min(len(words[k]), 5)

    for k, r in trie:
        if len(k) > 1:
            for n, x in enumerate(r):
                # 會 "can" is wui5 in every other source
                words[simp(k)][tuple("wui5" if (c, y) == ("會", "wui3") or (c, y) == ("会", "wui3") else y for c, y in zip(k, x))] += 2.5 - 0.1 * n

    files = sorted(glob.glob(f"{src}/hkcancor/*.cha"))
    dev = [f for f in files if bucket(os.path.basename(f)) != 0]
    spoken = collections.defaultdict(collections.Counter)
    for u in hkcancor(dev):
        for w, j in u:
            if han(w) and len(j) == len(w):
                spoken[simp(w)][tuple(j)] += 1
    for w, c in spoken.items():
        t = sum(c.values())
        if len(w) > 1:
            for j, n in c.items():
                # a reading heard at least twice, or one that a dictionary has
                if n >= 2 or j in words[w]:
                    words[w][j] += min(3.0, math.log2(1 + n)) * n / t

    # how often each reading of a character is heard inside words
    heard = collections.defaultdict(collections.Counter)
    for w, c in spoken.items():
        if len(w) == 1:
            continue
        for j, n in c.items():
            for x, y in zip(w, j):
                heard[x][y] += n

    default, own = {}, {}
    byform = collections.defaultdict(collections.Counter)
    for c, r in chars.items():
        k = simp(c)
        tot = sum(r.values()) or 1
        # the forms of a simplified character weigh by how often they are written
        for j, s in r.items():
            byform[k][j] += s / tot * math.log(2 + charfreq[c]) + (0.01 if c == k else 0)
        # a character that is its own simplified form: only what the traditional table lists (只 is not 隻)
        f = form_reads.get(c) or r if c == k else r
        own[c] = [j for j, s in sorted(f.items(), key=lambda x: -x[1]) if s > 0]
    for k, r in byform.items():
        t = sum(heard[k].values()) if k in heard else 0
        if t >= 8:
            m = sum(r.values())
            for j, n in heard[k].items():
                if j in r:
                    r[j] += m * n / t
        default[k] = r.most_common(1)[0][0]

    single = {}
    for w, c in spoken.items():
        if len(w) == 1 and sum(c.values()) >= 5 and w in default:
            j = c.most_common(1)[0][0][0]
            if j != default[w] and j in byform[w]:
                single[w] = j

    # written by hand: the plural suffix, one particle, 會 "can", and the localizers 上 下 (the verbs are in the word lists)
    default["哋"], default["囖"], default["会"] = "dei6", "lo1", "wui5"
    single.update({"哋": "dei6", "囖": "lo1", "会": "wui5", "上": "soeng6", "下": "haa6"})

    read = {w: c.most_common(1)[0][0] for w, c in words.items() if c and len(w) > 1}

    def compose(w):
        r, i = [], 0
        while i < len(w):
            for j in range(len(w), i, -1):
                if j - i > 1 and j - i < len(w) and w[i:j] in read:
                    r += read[w[i:j]]
                    i = j
                    break
            else:
                r.append(default.get(w[i], "?"))
                i += 1
        return tuple(r)

    vocab = {}
    for w in set(freq) | set(read):
        if not 2 <= len(w) <= MAX_LEN or not all(c in default for c in w):
            continue
        f = max(freq.get(w, 0), 1) + 20 * sum(spoken[w].values() if w in spoken else ())
        r, c = read.get(w), compose(w)
        if r or freq.get(w, 0) >= 400:
            vocab[w] = (f, r or c)
    # by hand: heavy and near after an adverb of degree keep the spoken readings cung5, kan5; 啱 is ngaam1 as in 啱啱
    for w, r in {"好重": "hou2 cung5", "太重": "taai3 cung5", "咁重": "gam3 cung5", "几重": "gei2 cung5", "好近": "hou2 kan5", "太近": "taai3 kan5", "咁近": "gam3 kan5", "几近": "gei2 kan5"}.items():
        vocab[w] = (vocab[w][0] if w in vocab else 3000, tuple(r.split()))
    # 會唔會, 點解會: "can" here too; the changed or spoken readings of common words; frequent enough to stay one word
    for w, (f, r) in list(vocab.items()):
        if "会" in w and "wui3" in r:
            vocab[w] = (f, tuple("wui5" if (c, x) == ("会", "wui3") else x for c, x in zip(w, r)))
    for l in HAND.split(","):
        w, *r = l.split()
        vocab[w] = (max(vocab.get(w, (0,))[0], 3000 if len(w) < 4 else 1), tuple(r))
    single["哗"] = "waa3"
    single["啱"] = "ngaam1"
    sf = {c: max(freq.get(c, 0), 1) + 20 * (sum(spoken[c].values()) if c in spoken else 0) for c in default}
    lt = math.log(sum(f for f, _ in vocab.values()) + sum(sf.values()))
    n_read = 0
    with open(out, "w", encoding="utf8") as o:
        o.write("# polyg2p Cantonese lexicon, built by tools/build_yue.py (sources and licences: NOTICE)\n[chars]\n")
        by = collections.defaultdict(list)
        for c, r in sorted(default.items()):
            by[r].append(c)
        for r in sorted(by):
            o.write(f"{r}\t{''.join(by[r])}\n")
        o.write("[single]\n")
        for c in sorted(default):
            if sf[c] > 1 or c in single:
                o.write(f"{c}\t{round((lt - math.log(sf[c])) * 10)}" + (f"\t{single[c]}" if c in single else "") + "\n")
        o.write("[trad]\n")
        for a in sorted(set(t2s) | set(t2s.values())):
            s = t2s.get(a, a)
            if s not in default:
                continue
            # the readings of this form where they are fewer than those of the simplified character; for a character
            # that is its own simplified form (只, beside 隻) they hold in traditional text
            lim = ""
            if a in own and len(byform[s]) > 1 and set(byform[s]) - set(own[a]):
                lim = "\t" + " ".join(own[a])
            if a != s or lim:
                o.write(f"{a}{s}{lim}\n")
        o.write("[words]\n")
        for w in sorted(vocab):
            f, r = vocab[w]
            k = max(0, round((lt - math.log(f)) * 10))
            if r != tuple(default[c] for c in w):
                n_read += 1
                o.write(f"{w}\t{k}\t{' '.join(r)}\n")
            else:
                o.write(f"{w}\t{k}\n")
    print(len(default), "characters,", len(vocab), "words,", n_read, "with a reading,", os.path.getsize(out), "bytes;", len(dev), "HKCanCor files used,", len(files) - len(dev), "held out", file=sys.stderr)


if __name__ == "__main__":
    main()
