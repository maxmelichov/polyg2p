"""uk_accents.lex for your own data directory: the stress of 2.89 M Ukrainian forms, from the trie of lang-uk/ukrainian-word-stress.

NOT SHIPPED. The licence of the source dictionary is unclear: the package is MIT, but it compiles
lang-uk/ukrainian-word-stress-dictionary, which states no licence and names "Словники України" (Ukrainian Lingua-Information Fund)
as its basis. Nothing built with this script is in the repository or the wheel, and nothing derived from it may be added.

usage: uk_build_lex.py stress.trie tags.py out.tsv [counts.json]     then: build_lex out.tsv uk_accents.lex
needs marisa-trie. tags.py is read as text (the byte codes of the morphological tags), not run.

Value: the stressed vowel counted from the end. A form with several stresses lists `default <TAB> index:codes ...`; the codes
are the cases that take the stress (lower case singular, upper case plural: n g d a i l v; `x` verb, `j` adjective, `-` other).
The default is the reading heard most often in the stress-marked Voice of America text (counts.json, tools/uk_ctx_rows.py),
else the only reading with a nominative, else the first reading of the trie; DEFAULTS are set by hand.
"""
import ast, json, re, sys

V = "аеєиіїоуюя"
CASE = {"Case=Nom": "n", "Case=Gen": "g", "Case=Dat": "d", "Case=Acc": "a", "Case=Ins": "i", "Case=Loc": "l", "Case=Voc": "v"}


# word: usual stress (vowel index from the end) where the priors pick the rare variant
DEFAULTS = {
    "гора": 0, "господи": 2, "гуде": 0, "нічим": 0, "панів": 0, "роса": 0, "сидячи": 0, "таксі": 0, "тяжка": 0, "юрко": 0, "юрку": 0,
    "держава": 1, "держави": 1, "державі": 1, "державу": 1, "державою": 2, "державо": 1, "державам": 1, "державами": 2, "державах": 1,
}


def vowel_index(w, pos):
    return sum(c in V for c in w[:pos]) - 1


class Trie:
    def __init__(self, path, tags_py):
        import marisa_trie

        self.t = marisa_trie.BytesTrie()
        self.t.load(path)
        src = open(tags_py, encoding="utf8").read()
        self.tag = {v: k for k, v in ast.literal_eval(src[src.index("{") : src.index("}") + 1]).items()}

    def entries(self, value):
        """[(set of stressed vowels, tag list)]"""
        if b"\xff" not in value and b"\xfe" not in value:
            return [(tuple(value), [])]
        out = []
        for e in value.split(b"\xff"):
            if e:
                p, tg = e.split(b"\xfe")
                out.append((tuple(p), [self.tag.get(bytes([b]), "") for b in tg]))
        return out

    def options(self, w):
        """stressed vowel indices the dictionary allows for a lower-case form, None when it is not listed"""
        vs = [v[0] for v in (self.t.get(w), self.t.get(w.capitalize())) if v]  # київ is кий (gen. pl.) and Київ
        return {vowel_index(w, p) for v in vs for e, _ in self.entries(v) for p in e} or None



def code(tags):
    if any(t.startswith("VerbForm") or t == "upos=VERB" for t in tags):
        return "x"
    if "upos=ADJ" in tags:
        c = [CASE[t] for t in tags if t in CASE]
        return "j" + "".join(x.upper() if "Number=Plur" in tags else x for x in c)
    c = [CASE[t] for t in tags if t in CASE]
    return "".join(x.upper() if "Number=Plur" in tags else x for x in c) or "-"


def main():
    d = Trie(*sys.argv[1:3])
    counts = json.load(open(sys.argv[4], encoding="utf8")) if len(sys.argv) > 4 else {}
    forms = {}
    for w, v in d.t.iteritems():
        lw = w.lower()
        if not re.fullmatch("[а-щьюяґєії']+", lw) or sum(c in V for c in lw) < 2:
            continue
        forms.setdefault(lw, []).extend(d.entries(v))
    n = 0
    with open(sys.argv[3], "w", encoding="utf8") as f:
        for w, es in sorted(forms.items()):
            nv = sum(c in V for c in w)
            by = {}
            for pos, tags in es:
                for p in pos:
                    by.setdefault(nv - 1 - vowel_index(w, p), []).append(code(tags))
            c = {nv - 1 - int(k): x for k, x in counts.get(w, {}).items()}
            nom = [k for k in by if "n" in "".join(by[k]).lower()]
            order = sorted(by, key=lambda k: -c.get(k, 0)) if any(k in c for k in by) else sorted(by, key=lambda k: len(nom) != 1 or k != nom[0])
            order.sort(key=lambda k: k != DEFAULTS.get(w, k))
            if len(by) == 1:
                f.write(f"{w}\t{order[0]}\n")
            else:
                n += 1
                f.write(f"{w}\t{order[0]}\t" + "\t".join(f"{k}:{''.join(sorted(set(''.join(by[k]))))}" for k in order) + "\n")
    print(len(forms), "forms,", n, "with several stresses")


if __name__ == "__main__":
    main()
