"""The strict split behind the scores of da.g2p and sv.g2p (docs/results/da.md, sv.md): a part of the word families of an NST lexicon is held out.

    strict_split.py da dan030224NST.pron OUT                      the list of tools/da_build_lex.py
    strict_split.py sv swe030224NST.pron OUT LIST.tsv [NEW.tsv]   LIST is the output of tools/sv_nst_lex.py as it was at a6326653 (git show), from which the
                                                                  test words were drawn; NEW, that of today, gives the readings to learn and the words added since
    strict_split.py score GOLD READINGS...                        files with one reading a line, all for the same words

A family is the first four letters of a stem without its prefixes and endings; a compound has one for each part, by NST's marks and by looking for listed words
in it. A test word has held-out families only, a training word none (a word with both is in neither), and a test word that shares 70% of its letters from the
start with a training word is dropped. OUT gets train.tsv (for tools/train_lex_g2p.py), lex.tsv (for build_lex: the lexicon of the program that is scored),
dev.tsv (3,000 words, for choices) and final.tsv (the others, scored once: 4,370 Danish, 7,000 Swedish).

The published scores compare what the program says for the words of final.tsv with OUT's lexicon and model to what it says with the full lexicon."""
import collections
import hashlib
import os
import random
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

RULES = {
    "da": dict(
        prefixes="under over mellem efter mod til ind ud op af an be ge for fore gen mis sam ned hen bi på om u er und van",
        endings="ernes erne enes ene ens ets ers ende endes ede edes et en er es e s t te r n", by_length=False,
        derivation="hed heds heden lig ligt lige ning ningen ninger else elser isk iske ing ingen inger bar som dom skab eri er ere est este agtig mæssig løs løse fuld fri",
        vowels="aeiouyæøå", fold=("æøåéö", "aoaeo"), links=("", "s", "e", "er", "n"), parts=10, tests=None),
    "sv": dict(
        prefixes="under över mellan efter mot till in ut upp ned av an be för fram bort från hem om på per re sam sön van åter miss mis o er",
        endings="ernas ornas arnas erna orna arna andes ande endes ende ades ade ad at ats ats ens ets ers ars ors en et er ar or as es e a s t n na ns de te it its its are aste ast",
        by_length=True,
        derivation="het hets heten heter lig ligt liga ning ningen ningar else elser isk iska iskt ing ingen inga bar bart som dom skap eri ist ism ere are arna este agtig mässig lös löst "
        "full fri ande ende",
        vowels="aeiouyåäö", fold=("äöåé", "aoae"), links=("", "s", "e", "o", "u", "a"), parts=12, tests=10000),
}


class Families:
    def __init__(self, code, words, nst):
        r = RULES[code]
        self.pre = sorted(r["prefixes"].split(), key=len, reverse=True)
        self.end = sorted(r["endings"].split(), key=len, reverse=True) if r["by_length"] else r["endings"].split()
        self.affixes = set(r["derivation"].split()) | set(self.pre) | set(self.end)
        self.vowel, self.fold, self.links, self.n = re.compile(f"[{r['vowels']}]"), str.maketrans(*r["fold"]), r["links"], r["parts"]
        self.words = {w.lower() for w in words}
        self.marked = collections.defaultdict(set)
        for line in open(nst, encoding="latin-1"):
            f = line.split(";")
            if len(f) > 11 and "+" in f[3]:
                self.marked[f[0].lower()] |= {x for x in f[3].lower().split("+") if len(x) > 2}

    def key(self, x):
        for p in self.pre:
            if x.startswith(p) and len(x) - len(p) >= 4 and self.vowel.search(x[len(p):]):
                x = x[len(p):]
                break
        cut = True
        while cut:
            cut = False
            for e in self.end:
                if x.endswith(e) and len(x) - len(e) >= 3 and self.vowel.search(x[:-len(e)]):
                    x, cut = x[:-len(e)], True
                    break
        return re.sub(r"(.)\1", r"\1", x.translate(self.fold))[:4]

    def splits(self, w):
        good = lambda x: len(x) >= 3 and x in self.words and x not in self.affixes
        out = set()
        for i in range(3, len(w) - 2):
            if good(w[i:]):
                heads = [w[:i][: i - len(k)] for k in self.links if w[:i].endswith(k)]
                out |= {y for h in heads if good(h) for y in (h, w[i:])}
        return out

    def held(self, w):
        """of each family of the word: is it held out?"""
        w = w.lower()
        parts = self.marked.get(w, set())
        more = self.splits(w) | {y for p in parts for y in self.splits(p)}
        keys = {self.key(x) for x in (parts | more or {w}) | (set() if parts else {w})}
        return [int(hashlib.md5(("fam|" + k).encode()).hexdigest(), 16) % self.n == 0 for k in keys]


def read(path):
    out = {}
    for line in open(path, encoding="utf8"):
        w, p = line.rstrip("\n").split("\t")[:2]
        out.setdefault(w, p)
    return out


def split(code, nst, out, old=None, new=None):
    if code == "da":
        import da_build_lex as d
        lex = {w: p for w, p in ((w, d.convert(d.choose(c))) for w, c in d.read_nst(nst).items()) if p}
    else:
        lex = read(old)
    fam = Families(code, lex, nst)
    held = {w: fam.held(w) for w in lex}
    train = [w for w in lex if not any(held[w])]
    starts = {w[:n].lower() for w in train for n in range(4, len(w) + 1)}
    near = lambda w: max([n for n in range(4, len(w) + 1) if w[:n].lower() in starts] or [0]) / len(w) >= 0.7
    test = [w for w in lex if all(held[w]) and not near(w)]
    random.Random(1).shuffle(test)
    test = test[: RULES[code]["tests"]]
    now = read(new) if new else lex
    words = [w for w in now if w in lex and not any(held[w])] + [w for w in now if w not in lex and not any(fam.held(w))]
    one = lambda w: now[w].count("ˈ") == 1 and w.isalpha()
    os.makedirs(out, exist_ok=True)
    low = {}
    for w in words:
        if one(w):
            low.setdefault(w.lower(), now[w])
    for name, rows in (("train", low.items()), ("lex", ((w, now[w]) for w in words)), ("dev", ((w, lex[w]) for w in test[:3000])), ("final", ((w, lex[w]) for w in test[3000:]))):
        rows = list(rows)
        with open(os.path.join(out, name + ".tsv"), "w", encoding="utf8") as f:
            f.writelines(f"{w}\t{p}\n" for w, p in rows)
        print(name, len(rows))


def score(gold, *files):
    bare = lambda p: re.sub("[ˈˌ]", "", p)
    vowels = re.compile("[aeiouyæøœɶɛɑɒʌɔəɐ](?!\u032f)")
    place = lambda p: len(vowels.findall(p.split("ˈ")[0])) if "ˈ" in p else None

    def far(a, b):
        d = list(range(len(b) + 1))
        for i, x in enumerate(a, 1):
            q, d[0] = d[0], i
            for j, y in enumerate(b, 1):
                q, d[j] = d[j], min(d[j] + 1, d[j - 1] + 1, q + (x != y))
        return d[-1]

    g = open(gold, encoding="utf8").read().split("\n")
    for name in files:
        p = open(name, encoding="utf8").read().split("\n")
        assert len(p) == len(g), f"{name}: {len(p)} lines, {len(g)} in {gold}"
        rows = [(x, y) for x, y in zip(p, g) if y]
        share = lambda f: f"{100 * sum(f(x) == f(y) for x, y in rows) / len(rows):.1f}%"
        per = 100 * sum(far(bare(x), bare(y)) for x, y in rows) / sum(len(bare(y)) for _, y in rows)
        print(f"{name}: {len(rows)} words, right {share(str)}, main stress {share(place)}, without stress marks {share(bare)}, "
              f"without stress and stød {share(lambda x: bare(x).replace('ˀ', ''))}, PER {per:.2f}%")


if __name__ == "__main__":
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    (score if sys.argv[1] == "score" else split)(*(sys.argv[2:] if sys.argv[1] == "score" else sys.argv[1:]))
