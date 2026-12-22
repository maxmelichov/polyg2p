"""Vowel length for Old English (data/rules/ang.rules), learned from the headwords of the Bosworth-Toller dictionary.

    uv run tools/ang_length_rules.py bosworth_entries_export.csv data/rules/ang.rules

The spelling of the manuscripts has no length marks; the dictionary writes them (hús, wíf). Source: O. Tichy, M. Rocek (eds.),
An Anglo-Saxon Dictionary Online (Bosworth, Toller), https://hdl.handle.net/11234/1-3532, CC BY 4.0.

A back-off tree over growing windows of letters around each vowel: a rule `ea > æ ɑ̯ː / #d_þ` is written where the
majority label of a window differs from what the next smaller window says. Simple inflected forms are added to every
headword, so that a rule does not lean on its ending. The rules go to the block between the two `// length` lines; in
[map] the first of two rules of the same length wins, so the widest windows come first.
"""
import collections, csv, re, sys, unicodedata

ACC = {"á": "a", "é": "e", "í": "i", "ó": "o", "ú": "u", "ý": "y", "ǽ": "æ"}
V = "aeiouyæ"
DI = ("ea", "eo", "ie", "io")
PH = {"a": "ɑ", "æ": "æ", "e": "e", "i": "i", "o": "o", "u": "u", "y": "y", "ea": "æ ɑ̯", "eo": "e o̯", "ie": "i y̯", "io": "i u̯"}
WINDOWS = [(0, 0), (1, 1), (2, 2), (3, 2), (3, 3), (4, 3)]
MIN_COUNT, MIN_SHARE, MIN_GAIN = 2, 0.6, 1.0


def headwords(path):
    csv.field_size_limit(10**9)
    out = set()
    for r in csv.reader(open(path, encoding="utf8"), delimiter=";", quotechar='"'):
        w = unicodedata.normalize("NFC", r[1].strip().lower()).replace("ð", "þ") if len(r) > 1 else ""
        if not re.fullmatch(r"[a-záéíóúýæǽþ\-]+", w) or len(w.strip("-")) < 2:
            continue
        w = "~" + w.strip("-") if w.startswith("-") else w.strip("-")
        if w.startswith("a-"):  # the prefix is long, the dictionary leaves it unmarked
            w = "á" + w[1:]
        out.add(w.replace("-", ""))
    return sorted(out)


def forms(w):
    """The word and a few inflected forms."""
    yield w
    if w.endswith("an"):
        s = w[:-2]
        if s.endswith("i"):
            yield from (s[:-1] + e for e in ("ode", "aþ", "ige", "od", "iaþ"))
        else:
            yield from (s + e for e in ("e", "eþ", "aþ", "on", "de", "ende"))
    elif w.endswith(("a", "e")) and len(w) > 3:
        yield from (w[:-1] + e for e in ("an", "um", "ena"))
    elif w[-1] not in V + "".join(ACC):
        yield from (w + e for e in ("e", "es", "um", "as", "ne", "ra"))


def vowels(w):
    plain = "".join(ACC.get(c, c) for c in w)
    i, out = 0, []
    while i < len(w):
        n = 2 if plain[i : i + 2] in DI else 1
        if plain[i] in V:
            out.append((i, plain[i : i + n], any(c in ACC for c in w[i : i + n])))
        i += n
    return plain, out


def learn(ex):
    cut = lambda l, r, win: (l[max(0, len(l) - win[0]) :], r[: win[1]])
    count = [collections.defaultdict(collections.Counter) for _ in WINDOWS]
    for l, r, y, w in ex:
        for k, win in enumerate(WINDOWS):
            count[k][cut(l, r, win)][y] += w
    root = count[0][("", "")].most_common(1)[0][0]
    pred, rules = {("", ""): root}, []
    for k in range(1, len(WINDOWS)):
        new, found = {}, []
        for (l, r), c in count[k].items():
            p = pred.get(cut(l, r, WINDOWS[k - 1]), root)
            y, n = c.most_common(1)[0]
            if y != p and n >= MIN_COUNT and n / sum(c.values()) >= MIN_SHARE and n - c[p] >= MIN_GAIN:
                new[(l, r)] = y
                found.append((l, r, y))
            else:
                new[(l, r)] = p
        pred, rules = new, sorted(found) + rules
    return root, rules


def main():
    ex = collections.defaultdict(list)
    for w in headwords(sys.argv[1]):
        edge = "" if w.startswith("~") else "#"
        for k, f in enumerate(forms(w.lstrip("~"))):
            plain, vs = vowels(f)
            for i, g, long in vs:
                ex[g].append((edge + plain[:i], plain[i + len(g) :] + "#", long, 1.0 if k == 0 else 0.35))
    lines = []
    for g in sorted(ex):
        root, rules = learn(ex[g])
        lines += [f"{g} > {PH[g]}{'ː' if y else ''} / {l}_{r}" for l, r, y in rules]
        lines.append(f"{g} > {PH[g]}{'ː' if root else ''}")
    s = open(sys.argv[2], encoding="utf8").read()
    a, b = s.index("// length: begin"), s.index("// length: end")
    head = s[a:].split("\n", 1)[0]
    open(sys.argv[2], "w", encoding="utf8").write(s[:a] + head + "\n" + "\n".join(lines) + "\n" + s[b:])
    print(len(lines), "rules")


if __name__ == "__main__":
    main()
