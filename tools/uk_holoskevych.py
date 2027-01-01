"""data/uk_holoskevych_forms.tsv: Ukrainian stress from Hryhorii Holoskevych, Правописний словник (7th edition, Kharkiv 1929), about 40,000 words.

usage: uk_holoskevych.py build text.txt hrinchenko_all.tsv all.tsv      every form
       uk_holoskevych.py forms all.tsv > data/uk_holoskevych_forms.tsv      the same by stem (run by tools/count_tables.py)

text.txt is `pdftotext -layout` of the electronic edition of 2009, https://r2u.org.ua/main/dicts ("Поширюється безкоштовно. Виготовлення додаткових
копій вітається."). Status of the dictionary: NOTICE. Taken from an entry: the headword with its accent and the accented endings printed
after it; no explanations, no examples. Only forms and their stress are written.

The dictionary prints an ending with an accent where it differs from that of the headword (кова́ль, -ля́, but учи́тель, -ля), so the plural is printed and
the forms made from it are sure: батьки́, батька́м. The other forms are inflected with the functions and the sources of tools/uk_hrinchenko.py.

Spelling has changed since 1929, by rules: ґ is г (ґазета), ія before a consonant іа (матеріял), ля, лю, льо in loans ла, лу, ло (плян, клюб, бльок), ев at
the start єв (Европа), ав ау (авдиторія), єкт ект, -ости of the genitive -ості. A form spelled so today is added where the dictionary has no such form. No list of
modern words is looked at: a spelling that is not used any more stays in the table and is never asked for.

Left out: words on the list MODERN of tools/uk_hrinchenko.py (stress moved since 1909) where 1929 still has the stress of 1909, and MODERN below.
"""
import collections, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import uk_hrinchenko as U  # noqa: E402
from uk_hrinchenko import V, mark, nv, plain  # noqa: E402

LETTERS = "[а-щьюяґєії'" + U.A + "]+"
HEAD = "# Ukrainian forms with their stress from Hryhorii Holoskevych, Правописний словник (Kharkiv 1929), electronic edition of 2009: printed accents of the headwords and their endings, the other forms inflected from them by tools/uk_holoskevych.py. Status: NOTICE. Format: data/uk_hrinchenko_forms.tsv."
# (1929, today), one after the other
SPELLING = [("ґ", "г"), ("(?<=[^" + V + "'])ія(?=[^" + V + "]|$)(?!$)", "іа"), ("ія(?=[нлтвмгкрсбдчзшцп])", "іа"), ("льо", "ло"), ("ля", "ла"), ("лю", "лу"), ("^ев(?=[рг])", "єв"), ("^ав(?=[дтк])", "ау"), ("оєкт", "оект")]
# start of a form (or all of it, with $) whose stress has moved since 1929 (високи́й, після́, літа́ка), or whose frequent reading is another word (поклади́ of
# покласти, not по́клади). Noticed in the program's output for everyday sentences
# and on development words, no test word was compared with a list (docs/test-hygiene.md); the stress of today is not written down here
MODERN = re.compile("(" + "|".join("""
після$ припини$ висок(ий|а|е|і|ого|ому|им|их|ими|ій|ої|у|ою)$ помил(ка|ки|ку|ці|кою|ок|ками|ках|кам)$ заняття$ том(и|ів|ам|ами|ах|і)$ поклади$ попере(ди|дь|дж|д$) нещодавно$ двер(ей|ям|ях)$
літак[аоуи] значить$ гараж знайд(еш|е|емо|ете|уть)$ здал[аои] кольор слон(а|у|ом|ові|і)$ боги$ відповідальн давні$ язик(а|у|ом|ові|и|ів|ам|ами|ах)$ діагноз хокей вірш(ів|ам|ами|ах)$ розкаж розпоча
божевол попити$ синк[аоу] індик кіло$ людськ люб'язн назовні$ плас?к[аоиі] побажан фах(ом|у|и)$ видатн влуч перейдемо$ плюшев римлян спос[оі]б мілан чоловічк боки$ боків$ казна$ курив$ господар(і|ів|ям|ями|ях)$
астроном декільк голуб(и|ів|ам|ами|ах)$ кругом$ платн попередж базіка віднести$ горілиць$ жолуд запобіжн захисник звільн казані$ курите$ лети$ хаос майстр(и|ів|ам|ами|ах)$ насамперед$ нульов перевершит
перекладач поламан польщу$ пояснимо$ пролила$ раду$ самовіддан світять$ синю$ соки$ тираж шари$ імпортн імітує гаврил дрібн (рук|ног)(ам|ами|ах)$ головами$ головах$ плечах$ пила$ світить$ учить$ учиться$ паличк завагітн винагород щок(ах|ам|ами)$ сльоз(ах|ам|ами)$ вчителями$ запала$ гладить$
розумів$ білк[аиу]$ погоди$ кур(ить|иш|имо|ять)$ назву$ дорог(у|ою)$ острові$ закладі$ закладу$ добру$ музики$ здорові$ старш(ий|а|е|і|ого|ому|им|их|ій|у|ою|ої)$ волю$ замку$ сімей$ сільськ військов рад(ий|а|е|і)$
""".split()) + ")")


def join(b, p):
    """the printed ending replaces the word from the place where most of its letters agree"""
    lim = len(b) - (4 if re.search("ти(ся)$", b) else 2 if b.endswith("ти") else 0)
    best = None
    for i in range(1, lim):
        if b[i] == p[0]:
            n = 0
            while i + n < len(b) and n < len(p) and b[i + n] == p[n]:
                n += 1
            if best is None or n >= best[0]:
                best = n, i
    return b[: best[1]] + p if best else None


def printed(w, k, piece, prev=None):
    if piece[0] == "=":
        f, m = plain(piece[1:]), mark(piece[1:])
        return (f, 0 if m is None else m) if m != -1 and re.fullmatch("[а-щьюяґєії']+", f) else (None, None)
    p, m, f = plain(piece), mark(piece), None
    for b in ([prev[0]] if prev and prev[0] else []) + [w]:
        f = join(b, p)
        if f is None and re.fullmatch("[єеиї](ш|ть)(ся)?", p):
            r = re.sub("(ю|у)(ся)?$", "", b)
            f = r + p if r != b else None
        if f:
            break
    if not f or m == -1:
        return None, None
    kept = nv(f) - nv(p)
    if m is not None:
        return f, kept + m
    for kk in ([prev[1]] if prev and prev[1] is not None else []) + [k]:
        if kk < kept:
            return f, kk
    return None, None


def groups_of(line):
    """[[word, ending, ...], ...] of a line; an ending after ; has that sign before it, a whole form ="""
    l = re.split(r"\bдив\.|=|\bприкл", re.sub(r"\([^)]*\)?", "", line.lower()))[0]
    gs = []
    for sep, t in re.findall(r"(^|[,;!]| і | або )([^,;!]*?)(?=[,;!]| і | або |$)", l):
        if gs and re.match("(на|в|у|по|при|о|з) -?[^ ]", t.strip()):  # на зу́бі
            continue
        m = re.match("^(-?)(" + LETTERS + ")(?: .*)?$", t.strip(" .:?"))
        if not m:
            if gs:
                gs.append(None)
        elif m[1]:
            if gs and gs[-1]:
                gs[-1].append((";" if sep == ";" else "") + m[2])
        elif gs and gs[-1] and sep in ",;" and (U.A in m[2] or nv(m[2]) == 1) and plain(m[2])[:2] == plain(gs[-1][0])[:2]:
            gs[-1].append((";" if sep == ";" else "") + "=" + m[2])  # го́лос, голоси́; учи́ти, учу́: a whole form
        elif U.A in m[2] or nv(m[2]) == 1:
            gs.append([m[2]])
        else:
            gs.append(None)
    return gs


def plural(q, nom, gen):
    """батьки́, батька́м; мо́ви, мо́вам; зу́би, зубі́в, зуба́м: the endings of the plural after the printed nominative and genitive"""
    (f, k), e = nom, nom[0][-1]
    st = f[:-1]
    end = k == nv(f) - 1 or gen and gen[0] and gen[0][-2:] in ("ів", "їв") and gen[1] == nv(gen[0]) - 1
    for x in ("ам ами ах" if e in "иа" or st[-1] in "жчшщ" else "ям ями ях").split():
        q.add(st + x, nv(st) if end else k, 1)


def entry(q, w, k, ps, first):
    q.add(w, k, 0)
    many = [x for x in ps if x[0] == ";"]
    ps = [x.lstrip(";") for x in ps]
    if re.search("ти(ся)?$", w) and nv(w) > 1 and (ps or not w.endswith("сти")):
        one = printed(w, k, ps[0]) if ps else (None, None)
        two = printed(w, k, ps[1], one) if len(ps) > 1 else (None, None)
        U.verb(q, w, k, *one, *two)
        for x in ps[2:]:
            f = printed(w, k, x, two if two[0] else one)
            if f[0]:
                q.add(*f, 0)
        return
    if w.endswith(("ий", "ій")) and len(ps) > 1 and plain(ps[0])[-1] in "ая" and plain(ps[1])[-1] in "еє":
        U.adjective(q, w, k)
        return
    gen, last, fs = printed(w, k, ps[0]) if ps else (None, None), (None, None), []
    for x in ps:
        f = printed(w, k, x, last)
        fs.append(f)
        if f[0]:
            q.add(*f, 0)
            last = f
    if not first or not gen[0]:
        return
    at = next((i for i, x in enumerate(ps) if many and x == many[0][1:]), None)
    if at is not None and fs[at][0] and fs[at][0][-1] in "иіїая":
        plural(q, fs[at], fs[at + 1] if at + 1 < len(fs) else None)
    elif w[-1] in "иії" and gen[0][-2:] in ("ів", "їв", "ей") or w[-1] in "иії" and gen[0][-1] not in V:
        plural(q, (w, k), gen)
    e, c, label = gen[0][-1], w[-1], ""
    if c in "ая" and not w.endswith(("ння", "ття", "лля", "ззя", "сся", "ддя", "ччя", "жжя", "шшя")) and e in "иії":
        label = "ж"
    elif c in "оея" and e in "ая":
        label = "с"
    elif c not in V and e in "аяую":
        label = "м"
    elif c not in V and e in "иі":
        label = "ж"
    if label:
        x = U.Forms()
        U.noun(x, w, k, *gen, label)
        for f, r in x.f.items():
            for rank, s in r.items():
                q.f[f][rank + 1] |= s  # after the printed plural


def build(text, hrinchenko, out):
    h = open(text, encoding="utf8").read()
    h = re.sub(U.A + r" +(?=[а-яіїєґ])", U.A, re.sub("[’ʼ]", "'", h))
    o, n = U.Forms(), collections.Counter()
    for line in h.split("\n"):
        for l in [re.sub(r"\(с[яь]\)", "", line), re.sub(r"\((с[яь])\)", r"\1", line)] if "(ся)" in line else [line]:
            for i, g in enumerate(groups_of(l)):
                if not g:
                    continue
                w, k = plain(g[0]), mark(g[0])
                if k is None and nv(w) == 1:
                    k = 0
                if k is None or k == -1 or nv(w) > 1 and not re.fullmatch("[а-щьюяґєії']+", w):
                    n["no single accent"] += 1
                    continue
                n["used"] += 1
                q = U.Forms()
                entry(q, w, k, g[1:], i == 0)
                for f, r in q.f.items():
                    if w.endswith("ість") and len(w) > 4 and re.search(".ости$", f):
                        continue
                    for rank, s in r.items():
                        o.f[f][rank] |= s
    U.alternate(o)
    new = collections.defaultdict(set)
    for f in list(o.f):
        x = f
        for a, b in SPELLING:
            x = re.sub(a, b, x)
            if x != f and x not in o.f and nv(x) == nv(f):
                r = o.f[f]
                new[x] |= next(r[y] for y in sorted(r) if r[y])
    for x, s in new.items():
        o.f[x][9] |= s
    old = {l.split("\t")[0]: int(l.split("\t")[1]) for l in open(hrinchenko, encoding="utf8")}
    for f in [f for f in o.f if U.MODERN.match(f) and {old.get(f)} == next(o.f[f][y] for y in sorted(o.f[f]) if o.f[f][y])]:
        del o.f[f]
        n["moved since 1909"] += 1
    two = U.write(o, out)
    print(dict(n), len(o.f) - two, "forms,", len(new), "of them in today's spelling,", two, "with two accents left out")


def forms(tsv):
    U.forms(tsv, HEAD, lambda w, st: MODERN.match(w))


if __name__ == "__main__":
    {"build": build, "forms": forms}[sys.argv[1]](*sys.argv[2:])
