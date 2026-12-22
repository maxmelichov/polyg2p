"""data/num_gender.tsv: which form of 2, 3, 4 ... a counted noun takes (src/slavic_num.rs), as a decision list over endings.

usage: num_gender.py pl sgjp.tab.gz --text sentences ... > part.tsv
       num_gender.py uk stress.trie tags.py uk.tsv --text ...   |   num_gender.py be|cs|sk --text ...

pl: SGJP (BSD-2-Clause), http://sgjp.pl. uk: the word list of lang-uk/ukrainian-word-stress (MIT). be cs sk: the forms of the
same stem in the text (Tatoeba CC BY, Common Voice sentences CC0). Then `sort` the parts into one file.
Classes: f = feminine nominative plural (дві, dwie), p = masculine personal nominative plural (dwaj), q = masculine personal
genitive / accusative plural (dwóch, pięciu), - = the rest. A longer ending is listed only where it changes the class.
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


def paradigm(lang, text, trie=None, tags=None, words=None):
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
    known = None
    if trie:
        from uk_build_lex import Trie

        known = Trie(trie, tags)
    out = {}
    if words:  # the whole word list, with little weight
        for l in open(words, encoding="utf8"):
            w = l.split("\t")[0]
            if w.endswith(pl_) and "-" not in w and w not in voc:
                voc[w] = 0
    for w, n in list(voc.items()):
        e = next((e for e in sorted(pl_, key=len, reverse=True) if w.endswith(e)), None)
        if e is None or len(w) < 3 or (n < 2 and not known):
            continue
        st = w[: -len(e)]
        if known:
            has = lambda x: known.t.get(x) is not None
            if (e != "и" and (has(st + "им") or has(st + "ім"))) or has(st + "ла") or has(st[:-1] + "ла") or st.endswith("т") and has(st + "ь"):
                if not pair[w]:
                    continue  # an adjective or a verb
            f, m = any(has(st + x) for x in fem[:3]), any(has(st + x) for x in masc[:5])
            v = 1.0 * f - 1.0 * m if f or m else (0.7 if known.t.get(st + "ь") or known.t.get(st) else 0)
        else:
            f, m = sum(math.log1p(voc[st + x]) for x in fem), sum(math.log1p(voc[st + x]) for x in masc)
            v = (f - m) / (f + m + 1)
        if (lang == "be" and len(w) > 6 and w.endswith("сці")) or (lang == "uk" and len(w) > 5 and w.endswith("сті")):
            v = 1.0  # -сць, -сть
        v += 1.5 * max(-2, min(2, pair[w]))
        if abs(v) >= 0.3:
            out[w] = ({"f"} if v > 0 else {"-"}, abs(v) * (math.log1p(n) if n else 0.05), n)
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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("lang"); ap.add_argument("src", nargs="*"); ap.add_argument("--text", nargs="+", default=[]); ap.add_argument("--min", type=float, default=6)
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

        forms = {w: (settle(w, cs), 0.05 + 4 * math.log1p(freq[w]), freq[w]) for w, cs in pl(*a.src).items()}
        for w, (cs, _, n) in list(forms.items()):  # units of measure: the rare personal or feminine namesake does not count
            if "-" in cs and re.search("(metr|herc|amper|wolt|wat|dżul|decybel|promil)(y|e|i|ów)$", w):
                forms[w] = ({"-"}, 20.0, max(n, 5))
    else:
        forms = paradigm(a.lang, a.text, *a.src)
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
    ok = n = 0
    for w, (cs, _, _) in forms.items():
        s = "^" + w
        while s not in rule:
            s = s[1:]
        n += freq[w]; ok += freq[w] * (rule[s] in cs)
    print(f"{a.lang}: {len(rule)} rules, {len(forms)} forms, right on running words {100 * ok / max(1, n):.2f}%", file=sys.stderr)
    for s in sorted(rule):
        print(f"{a.lang}\t{s}\t{rule[s]}")


def pred_parent(rule, s):
    s = s[1:]
    while s not in rule:
        s = s[1:]
    return rule[s]


if __name__ == "__main__":
    main()
