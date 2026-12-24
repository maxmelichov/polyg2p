"""data/num_gender.tsv: which form of 2, 3, 4 ... a counted noun takes (src/slavic_num.rs), as a decision list over endings.

usage: num_gender.py pl sgjp.tab.gz --text sentences ... --count more sentences ... > part.tsv
       num_gender.py uk|be|cs|sk --text sentences ...
       num_gender.py pt|ro|mk|sr|bg|lt --text sentences ...   (f = the feminine form of 1 and 2, - = the other)

pl: SGJP (BSD-2-Clause), http://sgjp.pl. uk be cs sk: the forms of the same stem in the text (Tatoeba CC BY, Common Voice
sentences CC0). pt ro: the articles and determiners before the noun in Tatoeba; mk: the singular of the same stem.
Then `sort` the parts into one file.
Classes: f = feminine nominative plural (дві, dwie), p = masculine personal nominative plural (dwaj), q = masculine personal
genitive / accusative plural (dwóch, pięciu), - = the rest. A longer ending is listed only where it changes the class.
A form of a person and of something else (psów, kotów, członków) has the class of the more frequent noun: the numerals before it in the text
(pięć psów, pięciu członków) and its nominatives (te psy, ci członkowie; --count adds sentences for this), else the reading that SGJP does not
mark as colloquial, rare or old. Without either the word goes by its ending.
Words of --text (Tatoeba) weigh more than words that are only in the dictionary.
"""
import argparse, collections, glob, gzip, hashlib, math, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))


# plural endings, forms only a feminine has (instrumental singular first), forms only a masculine has, `two` feminine / masculine
ADJ = {"uk": ("і",), "be": ("ыя", "ія"), "cs": ("é", "í"), "sk": ("é", "e", "í")}
PARADIGM = {
    "uk": (("и", "і", "ї"), ("ою", "ею", "єю", "а", "я"), ("ом", "ем", "єм", "ів", "їв", ""), ("дві", "обидві"), ("два", "обидва")),
    "be": (("ы", "і"), ("ай", "ой", "яй", "аю", "ою", "а", "я"), ("ом", "ем", "ём", "аў", "яў", "оў", "ёў", ""), ("дзве", "абедзве"), ("два", "абодва")),
    "cs": (("y", "e", "ě", "i"), ("ou", "a", "ám", "ách"), ("em", "ů", "ům", ""), ("dvě", "obě"), ("dva", "oba")),
    "sk": (("y", "e", "i"), ("ou", "a", "u", "ám", "ách"), ("om", "ov", "och", ""), ("dve", "obe"), ("dva", "oba")),
}


def paradigm(lang, text):
    """gender of the plural forms from the other forms of the same stem: книжки is feminine because книжкою is a word"""
    pl_, fem, masc, two_f, two_m = PARADIGM[lang]
    voc, pair = collections.Counter(), collections.Counter()
    for path in text:
        for l in open(path, encoding="utf8"):
            t = l.rstrip("\n").split("\t")[-1].strip()
            if int(hashlib.sha256(t.encode()).hexdigest(), 16) % 5 == 0:
                continue  # the test fifth of the numeral benchmark is cut from the same sentences
            ws = re.findall(r"[^\W\d_]+(?:'[^\W\d_]+)*", t.lower().replace("’", "'"))
            voc.update(ws)
            for a, b in zip(ws, ws[1:]):
                if a in two_f: pair[b] += 1
                if a in two_m: pair[b] -= 1
            for a, b, c in zip(ws, ws[1:], ws[2:]):  # дві різні речі
                if len(b) > 4 and b.endswith(ADJ[lang]):
                    if a in two_f: pair[c] += 1
                    if a in two_m: pair[c] -= 1
    out = {}
    for w, n in list(voc.items()):
        e = next((e for e in sorted(pl_, key=len, reverse=True) if w.endswith(e)), None)
        if e is None or len(w) < 3 or n < 2:
            continue
        st = w[: -len(e)]
        if lang == "uk" and e != "и" and voc[st + "ого"] and not pair[w]:
            continue  # an adjective
        f, m = sum(math.log1p(voc[st + x]) for x in fem), sum(math.log1p(voc[st + x]) for x in masc)
        v = (f - m) / (f + m + 1)
        if (lang == "be" and len(w) > 6 and w.endswith("сці")) or (lang == "uk" and len(w) > 5 and w.endswith("сті")):
            v = 1.0  # -сць, -сть
        v += 1.5 * max(-2, min(2, pair[w]))
        if abs(v) >= 0.3:
            out[w] = ({"f"} if v > 0 else {"-"}, abs(v) * (math.log1p(n) if n else 0.05), n)
    return out


# pt ro: words that show the gender of the noun after them, feminine / masculine, the forms of 2 first
DET = {
    "pt": ("duas as das nas às estas essas aquelas muitas outras minhas suas nossas umas todas quantas poucas várias uma esta essa aquela minha sua nossa da na à outra toda",
           "dois os dos nos aos estes esses aqueles muitos outros meus seus nossos uns todos quantos poucos vários um este esse aquele meu seu nosso do no ao outro todo"),
    "ro": ("două multe aceste acele toate unele câte puține o această acea aceasta altă",
           "doi mulți acești acei toți unii câți puțini un acest acel acesta alt"),
    # mk bg lt: the noun after 1 (after 2 mk has the plural of the same stem, the others their own endings)
    "mk": ("две една оваа таа мојата твојата нашата секоја", "два еден овој тој мојот твојот нашиот секој", "едно секое"),
    "bg": ("една тази моята твоята нашата всяка друга нова", "един този моят твоят нашият всеки друг нов", "едно всяко"),
    "lt": ("viena ši ta mano tokia kita kiekviena nauja", "vienas šis tas toks kitas kiekvienas naujas"),
    # hr and bs read the rows of sr, in Latin letters; the third class is the neuter after 1
    "sr": ("dve dvije obe obje jedna ova moja tvoja naša vaša njegova njena svaka neka ove one",
           "dva oba jedan ovaj taj moj tvoj naš vaš njegov njen svaki neki ovi",
           "jedno svako njegovo njeno njihovo"),
}
ENDS = {"pt": "[aeoszrlm]$|[ãõ][oe]?s?$", "ro": "[aăeiuo]$|[^aăeiuo]$", "mk": "[иаое]$", "bg": "[аяое]$", "lt": "[aė]$", "sr": "[aeo]$|ost$|stvar$|reč$|riječ$|noć$|i$"}
CYR = dict(zip("абвгдђежзијклљмнњопрстћуфхцчџш", "a b v g d đ e ž z i j k l lj m n nj o p r s t ć u f h c č dž š".split()))


def determiners(lang, text):
    """gender from the determiners before the noun; ro also from the plural with the article (cărțile, băieții); mk from the singular"""
    f, m, *nt = (set(x.split()) for x in DET[lang])
    nt = nt[0] if nt else set()
    two_f, two_m = (x.split()[0] for x in DET[lang][:2])
    ev, voc, verb, o = collections.defaultdict(collections.Counter), collections.Counter(), collections.Counter(), collections.Counter()
    for path in text:
        for l in open(path, encoding="utf8"):
            t = l.rstrip("\n").split("\t")[-1].strip()
            if int(hashlib.sha256(t.encode()).hexdigest(), 16) % 5 == 0:
                continue
            t = t.lower()
            if lang == "sr":
                t = "".join(CYR.get(c, c) for c in t)
            ws = re.findall(r"[^\W\d_]+", t)
            voc.update(ws)
            for a, b in zip(ws, ws[1:]):
                if len(b) > 2 and a in nt:
                    ev[b]["n"] += 1
                if len(b) > 2 and (a in f or a in m):
                    ev[b]["f" if a in f else "-"] += 4 if a in (two_f, two_m) else 1
                    o[b] += a == "o"
                if lang == "ro" and a in ("nu", "să", "se", "îl", "îi", "mă", "te", "le", "ne", "vă", "îmi", "îți", "am", "ai", "au", "eu"):
                    verb[b] += 1
    if lang == "ro":  # `o` is also a pronoun: o iubesc
        for w in list(ev):
            if 5 * verb[w] > o[w] or w[-1] not in "ăeai":
                ev[w]["f"] = max(0, ev[w]["f"] - o[w])
    if lang == "ro":  # the plural of a feminine in -ă: firmă, firme
        for w in [w for w, c in ev.items() if w[-1] == "ă" and len(w) > 3 and c["f"] > 1 and c["f"] > 3 * c["-"]]:
            if voc[w[:-1] + "e"]:
                ev[w[:-1] + "e"]["f"] += ev[w]["f"]
    for w, n in voc.items():
        if lang == "ro" and len(w) > 4 and w.endswith("le") and w[-3] in "ei" and sum(ev[w[:-2]].values()) <= 2:
            # (casele, cărțile are plurals beside casă, carte; peretele, fluturele the singular of a masculine: peretelui, un perete)
            st = w[:-3]
            if ev[w[:-2]]["-"] or voc[w[:-2] + "lui"]:
                ev[w[:-2]]["-"] += 2 * voc[w[:-2] + "lui"]
            elif w[-3] == "i" or voc[st] + voc[st + "ă"] + voc[st + "a"] + voc[st + "ul"] + voc[st + "iu"]:
                ev[w[:-2]]["f"] += 2 * n
        if lang == "ro" and len(w) > 4 and w.endswith("ii") and voc[w[:-1]] and not voc[w[:-1] + "le"] and sum(ev[w[:-1]].values()) <= 2:
            ev[w[:-1]]["-"] += 2 * n
        if lang in ("mk", "bg") and w[-1] in "ая" and voc[w + "та"] > 1:  # книгата
            ev[w]["f"] += 2 * voc[w + "та"]
        if lang in ("mk", "bg") and w[-1] in "ое" and voc[w + "то"] > 1:  # селото
            ev[w]["n"] += 2 * voc[w + "то"]
        if lang == "sr" and len(w) > 3 and w[-1] in "ae":  # žena, ženu, ženom beside žene, and no nominative žen (grad, grada, gradu)
            st = w[:-1]
            if voc[st + "a"] > voc[st] and voc[st + "u"] and voc[st + "e"] and voc[st + "om"] + voc[st + "ama"]:
                ev[w]["f"] += 2 * n
        if lang == "lt" and w[-1] in "aė" and len(w) > 3:  # the locative and the genitive of the noun: knygoje, knygos
            ev[w]["f"] += 2 * min(voc[w[:-1] + ("oje" if w[-1] == "a" else "ėje")], voc[w[:-1] + ("os" if w[-1] == "a" else "ės")])
        if lang == "mk" and len(w) > 3 and w[-1] in "иа":
            st = w[:-1]
            hard = {"ц": "к", "з": "г", "с": "в"}.get(st[-1], st[-1])
            fem = voc[st + "а"] + voc[st + "ата"] + voc[st + "ја"] + voc[st + "јата"]
            masc = sum(voc[x] + voc[x + "от"] for x in {st, st[:-1] + hard})
            neut = voc[st + "о"] + voc[st + "ото"] + (voc[st + "е"] + voc[st + "ето"]) * (st[-1] in "њштц")
            if w[-1] == "и" and fem != masc:
                ev[w]["f" if fem > masc else "-"] += 2 * abs(fem - masc)
            if w[-1] == "а" and neut > max(masc, fem):
                ev[w]["f"] += 2 * neut
            elif w[-1] == "а" and masc > max(neut, fem):
                ev[w]["-"] += 2 * masc
    out = {}
    for w, c in ((w, c) for w, c in ev.items() if c):
        (g, k), n = c.most_common(1)[0], sum(c.values())
        if n > 1 and 2 * k - n >= 0.5 * n and re.search(ENDS[lang], w) and n >= 0.05 * voc[w]:
            out[w] = ({g}, math.log1p(n), n)
    # `x`: frequent words that hardly ever follow a determiner are no nouns (aproape, înainte), whatever their ending says
    for w, n in voc.items():
        if n > 4 and w not in out and sum(ev[w].values()) < 0.05 * n:
            out[w] = ({"x"}, 0, n)
    return out


def pl(path):
    out = collections.defaultdict(set)
    for l in gzip.open(path, "rt", encoding="utf8"):
        f = l.split("\t")
        if len(f) < 3 or not f[2].startswith("subst:") or not f[0].islower() or not f[0].isalpha():
            continue
        t = f[2].split(":")
        if "pl" not in t[1].split("."):
            continue
        case, g = t[2].split("."), t[3]
        if "nom" in case:
            out[f[0]].add("f" if g.startswith("f") else "p" if g.startswith("m1") else "-")
        if "gen" in case:
            out[f[0]].add("q" if g.startswith("m1") else "-")
    return out


FIVE = "pięć sześć siedem osiem dziewięć dziesięć jedenaście dwanaście piętnaście dwadzieścia trzydzieści kilka kilkanaście parę dwa trzy cztery sto".split()
FIVE_P = "pięciu sześciu siedmiu ośmiu dziewięciu dziesięciu jedenastu dwunastu piętnastu dwudziestu trzydziestu kilku kilkunastu paru dwóch trzech czterech stu dwaj trzej czterej".split()
# before these the same numeral is a genitive or a locative and says nothing
OBLIQUE = "od do z ze bez dla około koło oprócz podczas wśród spośród poniżej powyżej u obok w we na o po przy przez ponad tych tymi jednego jednej".split()


def persons(path, text, forms):
    """the forms with a personal and another reading: {form: (is it a person, evidence for a person, for the other)}, None = not known; and the
    forms that are an adjective or a verb too"""
    more = set()
    tie = {w for w, cs in forms.items() if cs & {"q", "p"} and cs & {"-", "f"}}
    rows, nom = collections.defaultdict(list), collections.defaultdict(lambda: collections.defaultdict(set))
    for l in gzip.open(path, "rt", encoding="utf8"):
        f = l.rstrip("\n").split("\t")
        if len(f) < 3 or not f[0].islower():
            continue
        t = f[2].split(":")
        if t[0] == "fin" or t[0] == "adj" and "pl" in t[1]:
            more.add(f[0])
        if t[0] != "subst" or "pl" not in t[1].split("."):
            continue
        person, case = t[3].startswith("m1"), t[2].split(".")
        if "nom" in case:
            nom[f[1]][person].add(f[0])
        if f[0] in tie and ("nom" in case or "gen" in case):
            rows[f[0]].append((f[1], person, bool(f[4:] and f[4])))
    freq, five, five_p, these, those = (collections.Counter() for _ in range(5))
    for p in text:
        for l in open(p, encoding="utf8"):
            t = l.rstrip("\n").split("\t")[-1].strip()
            if int(hashlib.sha256(t.encode()).hexdigest(), 16) % 5 == 0:
                continue
            ws = re.findall(r"[^\W\d_]+", t.lower())
            freq.update(ws)
            for p2, a, b in zip([""] + ws, ws, ws[1:]):
                five[b] += a in FIVE
                five_p[b] += a in FIVE_P and p2 not in OBLIQUE
                these[b] += a in ("te", "tamte", "moje", "nasze", "wszystkie")
                those[b] += a in ("ci", "tamci", "moi", "nasi", "wszyscy")
    out = {}
    for w, r in rows.items():
        n = {k: {x for l, person, _ in r if person == k for x in nom[l][k]} for k in (True, False)}
        own = {k: n[k] - n[not k] for k in n}
        yes = 3 * five_p[w] + sum(freq[x] + 2 * those[x] for x in own[True])
        no = 3 * five[w] + sum(freq[x] for x in own[False]) + 2 * sum(these[x] for x in n[False])
        plain = {k: any(person == k and not marked for _, person, marked in r) for k in (True, False)}
        if max(yes, no) > 1 and yes != no:
            out[w] = (yes > no, yes, no)
        elif plain[True] != plain[False]:
            out[w] = (plain[True], yes, no)
        else:
            out[w] = (None, yes, no)
    return out, more


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("lang"); ap.add_argument("src", nargs="*"); ap.add_argument("--text", nargs="+", default=[]); ap.add_argument("--count", nargs="+", default=[]); ap.add_argument("--min", type=float, default=6)
    a = ap.parse_args()
    freq, cnt = collections.Counter(), collections.defaultdict(collections.Counter)
    if a.lang == "pl":
        for p in a.text:
            for l in open(p, encoding="utf8"):
                if int(hashlib.sha256(l.rstrip("\n").split("\t")[-1].strip().encode()).hexdigest(), 16) % 5 == 0:
                    continue
                freq.update(re.findall(r"[^\W\d_]+", l.rstrip("\n").split("\t")[-1].lower()))
        # a form with a personal reading beside another one: the personal noun counts
        def settle(w, cs):
            """koty is the plural of kot and of a rare kota: the instrumental in the text decides"""
            if "f" in cs and "-" in cs:
                st = w[:-1]
                f = 2 * freq[st + "ą"] + freq[st + "ę"]
                m = 2 * freq[st + "em"] + 2 * freq[st + "iem"] + freq[st + "ów"]
                if f != m:
                    cs = cs - ({"-"} if f > m else {"f"})
            return cs

        read = pl(*a.src)
        forms = {w: (settle(w, cs), 0.05 + 4 * math.log1p(freq[w]), freq[w]) for w, cs in read.items()}
        for w, (cs, _, n) in list(forms.items()):  # units of measure: the rare personal or feminine namesake does not count
            if "-" in cs and re.search("(metr|herc|amper|wolt|wat|dżul|decybel|promil)(y|e|i|ów)$", w):
                forms[w] = ({"-"}, 20.0, max(n, 5))
    else:
        forms = (determiners if a.lang in DET else paradigm)(a.lang, a.text)
    if a.lang in DET:
        return sure(a.lang, forms)
    for w, (cs, x, n) in forms.items():
        freq[w] = n
        c = next(x for x in "qpf-" if x in cs)
        for k in range(0, min(len(w), 9) + 1):
            cnt[w[len(w) - k :]][c] += x
        cnt["^" + w][c] += x
    # top-down: a suffix is kept when it changes the prediction of its parent and wins back enough weight
    rule = {}

    def pred(s):
        while s not in rule:
            s = s[1:]
        return rule[s]

    rule[""] = cnt[""].most_common(1)[0][0]
    for s in sorted((s for s in cnt if s and s[0] != "^"), key=len):
        c = cnt[s]
        best, n = c.most_common(1)[0]
        if n - c[pred(s[1:])] >= a.min:
            rule[s] = best
    for s in cnt:
        if s[0:1] == "^":
            c = cnt[s]
            best, n = c.most_common(1)[0]
            if n - c[pred(s[1:])] >= (4 * math.log1p(3) if a.lang == "pl" else 0.8) and freq[s[1:]] >= 1:
                rule[s] = best
    # drop the ones that repeat their parent
    for s in sorted(rule, key=len, reverse=True):
        if s and rule[s] == pred_parent(rule, s):
            del rule[s]
    if a.lang == "pl":
        # whole words of the text that the endings get wrong: psów, kotów no persons, szefów, przodków persons (adjectives go by their noun)
        raw = collections.Counter(w for p in a.text + a.count for l in open(p, encoding="utf8") for w in re.findall(r"[^\W\d_]+", l))
        seen = collections.Counter()
        for w, n in raw.items():
            seen[w.lower()] += n
        tie, more = persons(*a.src, a.text + a.count, read)
        for w, cs in read.items():
            if seen[w] < 3 or w.endswith(("ych", "ich", "ani", "eni", "ci")):
                continue
            person, yes, no = tie.get(w, (None, 0, 0))
            # (Szkotów is no rope; nothing decides between the two readings; mili, chwieje)
            if w in tie and person is None or 2 * raw[w] < seen[w] and not cs & {"q", "p"} or w in more and "p" in cs:
                continue
            cs = cs if person is None else cs & {"q", "p"} if person else cs - {"q", "p"}
            now = pred("^" + w)
            if now not in cs and not (now == "p" and w in more) and (now in "qp" or cs & {"q", "p"}):
                rule["^" + w] = next(x for x in "qpf-" if x in cs)
                print(f"{w}\t{now} > {rule['^' + w]}\t{seen[w]}\tperson {yes}, other {no}" + ("" if person is None else ", tie"), file=sys.stderr)
    ok = n = 0
    for w, (cs, _, _) in forms.items():
        s = "^" + w
        while s not in rule:
            s = s[1:]
        n += freq[w]; ok += freq[w] * (rule[s] in cs)
    print(f"{a.lang}: {len(rule)} rules, {len(forms)} forms, right on running words {100 * ok / max(1, n):.2f}%", file=sys.stderr)
    for s in sorted(rule):
        print(f"{a.lang}\t{s}\t{rule[s]}")


def sure(lang, forms):
    """pt ro mk: only what is known. An ending of 12 words (ro 25) and more that agree in 98% of the cases, and the words that no such ending
    covers; there is no default, so a number before any other word (a verb, a month, an unknown noun) stays as it is"""
    ends = collections.defaultdict(collections.Counter)
    for w, (cs, x, n) in forms.items():
        for k in range(2, min(len(w) - 1, 7) + 1):
            ends[w[-k:]][min(cs)] += 1
    rule, wide = {}, {}
    for s in sorted(ends, key=len):
        best, n = ends[s].most_common(1)[0]
        no = ends[s]["x"]  # words that are no nouns: verbs with the ending
        t = sum(ends[s].values()) - no
        if best != "x" and t >= (25 if lang == "ro" else 12) and n >= 0.98 * t and no <= 0.1 * t and not any(s[k:] in rule for k in range(1, len(s))):
            rule[s], wide[s] = best, t >= 60
    for w, (cs, _, n) in forms.items():
        # (an ending of 60 words is surer than the silence of the text)
        if "x" in cs and any(wide.get(w[k:]) for k in range(1, len(w))):
            continue
        c = next((rule[w[k:]] for k in range(1, len(w)) if w[k:] in rule), None)
        if c not in cs and n > 2 and ("x" not in cs or c):
            rule["^" + w] = min(cs)
    if lang != "ro":  # nothing known and `-` read the same; ro has forms for the masculine (un leu)
        f = {s for s in rule if rule[s] in "fn"}
        rule = {s: c for s, c in rule.items() if c in "fn" or any(s.lstrip("^")[k:] in f for k in range(1, len(s)))}
    print(f"{lang}: {len(rule)} rules, {len(forms)} forms", file=sys.stderr)
    for s in sorted(rule):
        print(f"{lang}\t{s}\t{rule[s]}")


def pred_parent(rule, s):
    s = s[1:]
    while s not in rule:
        s = s[1:]
    return rule[s]


if __name__ == "__main__":
    main()
