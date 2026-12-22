# /// script
# requires-python = ">=3.9"
# ///
"""Build data/tl_stress.tsv: stress and final glottal stop of Tagalog words and roots.

Sources, all free to redistribute:
* L. Bloomfield, Tagalog Texts with Grammatical Analysis (1917), Project Gutenberg #50797, public domain:
  the glossary, headwords and derived forms, with his accent marks;
* S. G. Calderon, Diccionario Ingles-Espanol-Tagalog (1915), Project Gutenberg #20738, public domain:
  the Tagalog words he marks (acute: final stress, circumflex: final stress + glottal stop, grave: glottal stop);
* tools/tl_stress_own.txt, written by the polyg2p authors.

One line per class: `<class> TAB words`. Classes: 0 penultimate, 1 final, 2 penultimate + final glottal stop,
3 final + final glottal stop, 4 antepenultimate, 5 antepenultimate + final glottal stop. A word written `=w` holds for the bare word only.

usage: build_tl_stress.py bloomfield.txt calderon.txt > data/tl_stress.tsv
"""
import collections, os, re, sys, unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
ACUTE, GRAVE, CIRC = "́", "̀", "̂"


def plain(w):
    return unicodedata.normalize("NFC", "".join(c for c in unicodedata.normalize("NFD", w) if c not in (ACUTE, GRAVE, CIRC)))


def key(w):
    w = plain(w).lower()
    w = re.sub("ay(?=[bcdfghjklmnpqrstvwxyz])", "ai", w)
    return re.sub("aw(?=[bcdfghjklmnpqrstvwxyz])", "au", w)


def marks(w):
    out = []
    for c in unicodedata.normalize("NFD", w.lower()):
        if c in "aeiou":
            out.append("")
        elif c in (ACUTE, GRAVE, CIRC) and out:
            out[-1] = c
    return out


def modern(w):
    """(syllables after the stress, final glottal stop) from the marks of the modern orthography."""
    m = marks(w)
    if not m:
        return None
    if m[-1] == CIRC:
        return 0, 1
    ac = [i for i, x in enumerate(m[:-1] if m[-1] == GRAVE else m) if x == ACUTE]
    if ac:
        return len(m) - 1 - ac[-1], int(m[-1] == GRAVE)
    return (1 if len(m) > 1 else 0), int(m[-1] == GRAVE)


def bloomfield(path):
    """Glossary entries. Bloomfield writes every accent: the last one is the main stress of the modern language
    (an earlier accent is the length of a reduplicated syllable); a backquote is the glottal stop."""
    lines = open(path, encoding="utf8").read().split("\n")
    a = next(i for i, l in enumerate(lines) if l.startswith("-ága: umága"))
    z = next(i for i, l in enumerate(lines) if i > a and l.strip() == "NOTES")
    w1 = r"-?[A-Za-zñáéíóúàèìòù][a-zñáéíóúàèìòù`-]*"
    heads, forms = [], []

    def ana(w):
        g = w.endswith("`")
        m = marks(w)
        at = [i for i, x in enumerate(m) if x]
        if at:
            return plain(w.replace("`", "")).strip("-"), len(m) - 1 - at[-1], int(g)
        return None

    for l in lines[a:z]:
        m = re.match(rf"^({w1}(?:, {w1})*)(.*)$", l.strip())
        if not m:
            continue
        ws, rest = m.group(1).split(", "), m.group(2)
        head = not l.startswith(" ")
        for w in ws:
            r = ana(w)
            if r and "-" not in r[0]:
                (heads if head else forms).append(r)
        # `-tápos: tapòs ended`: the bound root, then the free word
        m2 = re.match(rf":\s*({w1})", rest) if head else None
        r = ana(m2.group(1)) if m2 else None
        if r and "-" not in r[0]:
            forms.append(r)
    return heads, forms


def calderon(path):
    text = unicodedata.normalize("NFC", open(path, encoding="utf8").read())
    seen = collections.defaultdict(collections.Counter)
    for e in re.split(r"\n\s*\n", text):
        ls = e.split("\n")
        if len(ls) < 3 or "[" not in ls[0]:
            continue
        for w in re.findall(r"[a-zñáéíóúàèìòùâêîôû]+(?:-[a-zñáéíóúàèìòùâêîôû]+)*", " ".join(ls[2:]).lower()):
            m = marks(w)
            marked = m and (m[-1] or any(m))
            seen[plain(w)][modern(w) if marked else None] += 1
    for w, c in seen.items():
        r = c.most_common(1)[0][0]
        # an accent further left than the penult is often a reduplication mark there: not used
        if r and r[0] < 2 and "-" not in w:
            yield w, r[0], r[1]


def main():
    out, exact = {}, {}
    for w in unicodedata.normalize("NFC", "\n".join(l for l in open(os.path.join(HERE, "tl_stress_own.txt"), encoding="utf8") if not l.startswith("#"))).split():
        d = exact if w.startswith("=") else out
        d.setdefault(key(w.lstrip("=")), modern(w))
    heads, forms = bloomfield(sys.argv[1])
    for w, k, g in heads:
        out.setdefault(key(w), (k, g))
    for w, k, g in calderon(sys.argv[2]):
        out.setdefault(key(w), (k, g))
    for w, k, g in forms:
        if key(w) not in out:
            exact.setdefault(key(w), (k, g))
        elif out[key(w)] != (k, g) and key(w) not in exact:
            pass  # the headword's reading stays
    cls = collections.defaultdict(list)
    for d, eq in ((out, ""), (exact, "=")):
        for w, (k, g) in d.items():
            if k <= 2 and re.fullmatch("[a-zñ]+", w):
                cls[{(1, 0): 0, (0, 0): 1, (1, 1): 2, (0, 1): 3, (2, 0): 4, (2, 1): 5}[k, g]].append(eq + w)
    print("# Generated by tools/build_tl_stress.py from public-domain dictionaries and the authors' own list; see there.")
    for c in sorted(cls):
        print(f"{c}\t{' '.join(sorted(cls[c]))}")


main()
