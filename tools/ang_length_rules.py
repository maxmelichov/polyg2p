"""Vowel length for Old English (data/rules/ang.rules), learned from the headwords of the Bosworth-Toller dictionary.

    uv run tools/ang_length_rules.py bosworth_entries_export.csv data/rules/ang.rules

The spelling of the manuscripts has no length marks; the dictionary writes them (hús, wíf). Source: O. Tichy, M. Rocek (eds.),
An Anglo-Saxon Dictionary Online (Bosworth, Toller), https://hdl.handle.net/11234/1-3532, CC BY 4.0.

A back-off tree over growing windows of letters around each vowel: a rule `ea > æ ɑ̯ː / #d_þ` is written where the
majority label of a window differs from what the next smaller window says. Inflected forms, and the word with ge- be- for-,
and the past stems of strong verbs are added to every headword, so that a rule does not lean on its ending or on the word boundary. The rules go to the block between the two `// length` lines; in
[map] the first of two rules of the same length wins, so the widest windows come first.
"""
import collections, csv, re, sys, unicodedata

ACC = {"á": "a", "é": "e", "í": "i", "ó": "o", "ú": "u", "ý": "y", "ǽ": "æ"}
V = "aeiouyæ"
DI = ("ea", "eo", "ie", "io")
PH = {"a": "ɑ", "æ": "æ", "e": "e", "i": "i", "o": "o", "u": "u", "y": "y", "ea": "æ ɑ̯", "eo": "e o̯", "ie": "i y̯", "io": "i u̯"}
WINDOWS = [(0, 0), (1, 1), (2, 2), (3, 2), (3, 3), (4, 3)]
MIN_COUNT, MIN_SHARE, MIN_GAIN = 2, 0.6, 1.0
# The tables of Wikipedia "Old English grammar", in full: the article (þǣm: the dictionary under se), þēs, hwā, the personal pronouns, the prepositions,
# bēon wesan dōn gān willan, and the past of the preterite-present verbs.
# beneoþan and underneoþan are short, as in the dictionary (the page has ēo).
GRAMMAR = """
sē sēo þæt þone þā þæs þǣre þām þon þȳ þāra þǣm
þēs þis þēos þisne þās þisses þisse þissa þissum
hwā hwæt hwone hwæs hwām hwon hwȳ
ic wit wē þū git gē hē hit hēo hīe mē unc ūs þē inc ēow hine him hire mīn uncer ūre þīn incer ēower his heora
æfter ǣr æt andlang bæftan be bī beforan begeondan behindan binnan beneoþan betwēonum bufan būtan ēac for fram geond in
innan intō mid nēah of ofer on onbūtan ongēan oþ samod tō tōēacan tōforan tōgeagnes tōweard þurh under underneoþan uppon
ūtan wiþ wiþinnan wiþūtan ymb
bēon bēonne bēonde bēo bist biþ bēoþ wesan wesanne wesende eom eart is sind wæs wǣre wǣron sīe sīen wǣren wes wesaþ
dōn dōnne dōnde dō dēst dēþ dōþ dyde dydest dydon dyden gān gānne gānde gā gǣst gǣþ gāþ ēode ēodest ēodon ēoden
willan willenne willende wille wilt wile willaþ wolde woldest woldon willen wolden
āhte āhton dorste dorston mōste mōston wiste wiston cūþe cūþon gemunde gemundon ūþe ūþon dohte dohton genohte genohton
meahte meahton sceolde sceoldon þorfte þorfton
""".translate(str.maketrans("āēīōūȳǣ", "áéíóúýǽ")).split()


def headwords(path):
    """The headwords, and those of them that are conjunctions, prepositions, pronouns or numerals."""
    csv.field_size_limit(10**9)
    out, closed = set(), set()
    for r in csv.reader(open(path, encoding="utf8"), delimiter=";", quotechar='"'):
        w = unicodedata.normalize("NFC", r[1].strip().lower()).replace("ð", "þ") if len(r) > 1 else ""
        if not re.fullmatch(r"[a-záéíóúýæǽþ\-]+", w) or len(w.strip("-")) < 2:
            continue
        w = "~" + w.strip("-") if w.startswith("-") else w.strip("-")
        if w.startswith("a-"):  # the prefix is long, the dictionary leaves it unmarked
            w = "á" + w[1:]
        out.add(w.replace("-", ""))
        if re.search("<pos>(conjunction|preposition|pronoun|numeral)</pos>", r[2]):
            closed.add(w.replace("-", ""))
    return sorted(out), closed


def forms(w):
    """The word, its inflected forms and these with an unstressed prefix, each with a weight."""
    yield w, 1.0
    out = []
    if w.endswith("an"):
        s = w[:-2]
        if s.endswith("i"):
            out += [(s[:-1] + e, 0.35) for e in ("ode", "aþ", "ige", "od", "iaþ")]
            out += [(s[:-1] + e, 0.2) for e in ("odon", "ast", "odest", "ienne", "iende", "ung", "a")]
        else:
            out += [(s + e, 0.35) for e in ("e", "eþ", "aþ", "on", "de", "ende")]
            out += [(f, 0.35) for f in bare(w)[:1]]
            out += [(s + e, 0.2) for e in ("est", "enne", "endra", "ed", "ede", "edon", "don", "dest", "aþ", "en", "est", "end")]
    elif w.endswith(("a", "e")) and len(w) > 3:
        out += [(w[:-1] + e, 0.35) for e in ("an", "um", "ena")]
        out += [(w[:-1] + e, 0.2) for e in ("a", "e", "as", "es", "ra", "re", "ne", "u")]
    elif w[-1] not in V + "".join(ACC):
        out += [(w + e, 0.35) for e in ("e", "es", "um", "as", "ne", "ra")]
        out += [(w + e, 0.2) for e in ("a", "u", "an", "ena", "re", "est", "or", "líc", "líce", "nes")]
    yield from out
    if not w.startswith(("ge", "be", "for")):
        yield from ((p + w, 0.2) for p in ("ge", "be", "for"))


def past(w):
    """Past stems of the strong verbs, by the table of stem vowels in Wikipedia "Old English grammar"."""
    m = re.fullmatch(r"(.*g)(ie|i|y)([ft])an", w)
    if m:  # 5 after g: geaf, geáfon (forms in the dictionary under gifan and on-gitan)
        yield m[1] + "ea" + m[3]
        yield from (m[1] + "eá" + m[3] + e for e in ("on", "e", "en"))
        return
    m = re.fullmatch(r"(.*?)(í|eó|ú|a|á|ǽ|ó|e|ea|eá)([^aeiouyæáéíóúýǽ]*)(an|n)", w)
    if not m:
        return
    p, v, c, end = m.groups()
    if end == "an" and v == "í" and len(c) == 1:  # class 1
        stems = ["á" + c, "i" + c]
    elif end == "an" and v in ("eó", "ú") and len(c) == 1:  # 2
        stems = ["eá" + c, "u" + c, "o" + c]
    elif end == "an" and v == "e" and len(c) == 1:  # 4 and 5
        yield p + "æ" + c
        yield from (p + "ǽ" + c + e for e in ("on", "e", "en"))
        return
    elif end == "an" and v == "a" and c in ("r", "c", "d", "l", "f", "nd", "g", "n"):  # 6
        stems = ["ó" + c[-1]]
    elif v == "eá" and not c:  # sleán
        stems = ["óg"]
    elif end == "an" and v == "a" and c == "ng":  # 7: gangan, and onfón, hón
        stems = ["éng", "iéng", "eóng"]
    elif v == "ó" and p[-1:] in ("f", "h") and not c:
        stems = ["éng", "iéng"]
    elif end == "an" and (v == "ea" and c in ("ld", "ll") or v in ("eá", "á", "ó") and c in ("t", "p", "w")):
        stems = ["eó" + c]
    elif end == "an" and v in ("á", "ǽ") and c in ("t", "d"):
        stems = ["é" + c]
    else:
        return
    yield from (p + x + e for x in stems for e in ("", "on", "e", "en"))


def bare(w):
    """The forms of a verb without an ending: imperative and first past."""
    m = re.fullmatch(r"(.*[^i])an", w)
    if not m or len(m[1]) < 2 or m[1][-1] == m[1][-2] or m[1][-1] in V + "".join(ACC):
        return []
    return [m[1]] + [f for f in list(past(w))[:1] if f[-1:] == m[1][-1:]]


def examples(w):
    """The forms of a word; a second time with ie for y before r l and for ý, as early West Saxon writes."""
    out = list(forms(w)) + [(f, 0.35) for f in past(w)]
    for f, weight in out[:]:
        if "ý" in f:
            out.append((f.replace("ý", "ié"), weight / 2))
        elif re.search("y[rl]", f):
            out.append((f.replace("y", "ie"), weight / 2))
    return out


def vowels(w):
    plain = "".join(ACC.get(c, c) for c in w)
    i, out = 0, []
    while i < len(w):
        n = 2 if plain[i : i + 2] in DI else 1
        if plain[i] in V:
            out.append((i, plain[i : i + n], any(c in ACC for c in w[i : i + n])))
        i += n
    return plain, out


def learn(ex, whole):
    """whole: (left, right) of the words that may have a rule of their own, {(l, r): long}."""
    cut = lambda l, r, win: (l[max(0, len(l) - win[0]) :], r[: win[1]])
    count = [collections.defaultdict(collections.Counter) for _ in WINDOWS]
    for l, r, y, w in ex:
        for k, win in enumerate(WINDOWS):
            if len(l) >= win[0] or l[:1] == "#":  # what stands before a suffix (-dóm) is not known: no shorter window for it
                count[k][cut(l, r, win)][y] += w
    root = count[0][("", "")].most_common(1)[0][0]
    pred, rules, seen = {("", ""): root}, [], []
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
        seen.append(pred)
    says = lambda l, r: next((p[cut(l, r, w)] for p, w in zip(seen[::-1], WINDOWS[:0:-1]) if cut(l, r, w) in p), root)
    rules = sorted((l, r, y) for (l, r), y in whole.items() if y != says(l, r)) + rules
    return root, rules


def main():
    ex, single = collections.defaultdict(list), collections.defaultdict(lambda: collections.defaultdict(set))
    words, closed = headwords(sys.argv[1])
    for w in words:
        edge = "" if w.startswith("~") else "#"
        for f, weight in examples(w.lstrip("~")):
            plain, vs = vowels(f)
            for i, g, long in vs:
                ex[g].append((edge + plain[:i], plain[i + len(g) :] + "#", long, weight))
    # a word of one syllable, or of a class that has no endings, agrees with no other word: it counts alone, and so do the
    # imperative and the first past of a verb (lýs, rád), unless the spelling is both long and short
    verbs = [f for w in words if w[0] != "~" for f in bare(w)]
    alone = {vowels(w)[0] for w in [w for w in words if w in closed or len(vowels(w)[1]) == 1] + verbs}
    for w in [w for w in words + verbs if vowels(w)[0] in alone] + GRAMMAR:
        plain, vs = vowels(w)
        for i, g, long in vs:
            k = ("#" + plain[:i], plain[i + len(g) :] + "#")
            single[g][k] = {long} if w in GRAMMAR else single[g][k] | {long}
    lines = []
    for g in sorted(ex):
        root, rules = learn(ex[g], {k: min(v) for k, v in single[g].items() if len(v) == 1})
        lines += [f"{g} > {PH[g]}{'ː' if y else ''} / {l}_{r}" for l, r, y in rules]
        lines.append(f"{g} > {PH[g]}{'ː' if root else ''}")
    s = open(sys.argv[2], encoding="utf8").read()
    a, b = s.index("// length: begin"), s.index("// length: end")
    head = s[a:].split("\n", 1)[0]
    open(sys.argv[2], "w", encoding="utf8").write(s[:a] + head + "\n" + "\n".join(lines) + "\n" + s[b:])
    print(len(lines), "rules")


if __name__ == "__main__":
    main()
