"""Luxembourgish word list with readings from the Lëtzebuerger Online Dictionnaire (LOD, Zenter fir d'Lëtzebuerger
Sprooch, CC0) for lb.lex and lb.l2s.

    uv run --no-project tools/lb_build_lex.py new_lod-art.xml new_lod-tab.xml OUT_DIR [--held N]

Sources, both with the licence "Creative Commons Zero" on https://data.public.lu (publisher: Zenter fir d'Lëtzebuerger
Sprooch): "LOD - Linguistesch Daten" (new_lod-art.xml: headwords with IPA, part of speech, plurals, participles,
example sentences) and "LOD - Flexiounstabellen" (new_lod-tab.xml: verb conjugation, adjective declension).

Output (OUT_DIR): lb_lemma.tsv (word<TAB>IPA, the headwords), lb_forms.tsv (inflected form<TAB>headword; their
readings come from the headword's, see src/bin/train_l2s.rs), lb_held.tsv (with --held N: the headwords with
sha256(word) % N == 0, left out of the other two), lb_text.txt (the example sentences) and, if target/release holds the
tools, lb.l2s (letter-to-sound trees, src/l2s.rs) and lb.lex (the words the trees misread).

Notation: LOD's, which is also the symbol set of espeak-ng's lb voice (`ʀ` r, `ɕ ʑ` for ch / g after a front vowel, `χ ʁ`
after a back one, `ɐ` -er, `ɜɪ əʊ æːɪ ɑɪ ɑʊ iə uə` diphthongs), stress `ˈ` right before the vowel. Changed: the glides
`i̯ u̯` are j w; a one-syllable word, which LOD leaves unmarked, gets its `ˈ` unless it is a function word (article,
pronoun, preposition, conjunction, particle, the forms of sinn / hunn / ginn).
"""
import argparse, collections, hashlib, os, re, subprocess, sys, unicodedata
import xml.etree.ElementTree as ET

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
VOWEL = "aeiouyɑæəɐɜɛɪɔʊøœ"
FUNCTION = {"ART", "PRON", "PREP", "CONJ", "PART", "PREPART"}
WEAK = set("sinn ass sidd si war hunn hues huet hutt hu ginn gëtt gi vum zum um am beim net och wéi wou wa wann sech esou ze".split())
OK = set("abdefhijklmnopstuvwxyzɑæəɐɜɛɪɔʊøœɕχʀʁʃʒʑŋɲɡɹθðɥˈːˌ̯̃")


def norm(p, pos, word):
    p = unicodedata.normalize("NFD", p.strip()).replace("g", "ɡ").replace("̥", "").replace("͡", "").replace("'", "ˈ")
    p = p.replace("i̯", "j").replace("u̯", "w").replace("ʊ̯", "w").replace("y̯", "ɥ").replace("ɹ", "ʀ")
    p = p.replace(".", "").replace(" ", "")
    if set(p) - OK:
        return None
    if "ˈ" not in p and pos not in FUNCTION and word not in WEAK:
        k = next((i for i, c in enumerate(p) if c in VOWEL), None)
        if k is not None:
            p = p[:k] + "ˈ" + p[k:]
    return p


def ok_word(w):
    return bool(w) and all(c.isalpha() or c in "'’-" for c in w) and any(c.isalpha() for c in w)


SALT = ""


def held(w, n):
    return n > 0 and int(hashlib.sha256((SALT + w).encode()).hexdigest(), 16) % n == 0


def forms_of(entry_tab):
    """single-word forms in one conjugation or declension table: the first word of `badgen an`, every variant of a / b"""
    out = set()
    for x in entry_tab.iter():
        if x.tag in ("auxiliaryVerb",) or not x.text or not x.text.strip():
            continue
        for v in re.split(r"\s*/\s*", x.text.strip()):
            t = v.strip(" !.?").split()
            if not t:
                continue
            # periphrastic tenses (hunn agebadget, géif abadgen) hold the auxiliary first: take the last word;
            # separable verbs (badgen an) the first
            out.add(t[0] if entry_tab.get("separableVerb") == "yes" and t[-1] in SEP else t[-1])
    return out


SEP = set("an of op aus zou bäi mat no vir ëm un duerch hier hin fort eran erof erop eraus erëm zeréck ewech duer nidder lass fest "
          "iwwer ënner widder zesummen virun hannert laanscht dran drop derbäi derduerch derfir dermat dervun derzou virdrun "
          "weider wech eriwwer erduerch bei deel fern frou gläich gutt héich kaputt kenne kuerz lues méi nees nokucken oplossen "
          "riicht rop schwaarz stëll wäiss wouer ronderëm heem an'enaner zougutt virop virbäi dohin doheem donieft dovun "
          "op'enaner of'enaner un'enaner".split())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("art")
    ap.add_argument("tab")
    ap.add_argument("out")
    ap.add_argument("--held", type=int, default=0)
    ap.add_argument("--salt", default="", help="another held-out split")
    a = ap.parse_args()
    globals()["SALT"] = a.salt
    os.makedirs(a.out, exist_ok=True)
    lemma, ids, forms, bad = {}, {}, collections.defaultdict(set), 0
    text = []
    root = ET.parse(a.art).getroot()
    rank = {"PRON": 0, "ART": 0, "PREP": 0, "CONJ": 0, "PART": 0, "ADV": 1, "VRB": 2, "ADJ": 2, "SUBST": 3, "NP": 4, "INTERJ": 5, "NB": 1}
    order = {}
    for e in root:
        w = unicodedata.normalize("NFC", (e.findtext("lemma") or "").strip())
        pos = e.findtext(".//partOfSpeech") or ""
        for ex in e.iter("example"):
            for t in ex.iter("text"):
                ws = [x.text for x in t if x.tag in ("word", "inflectedHeadword") and x.text]
                if ws:
                    text.append(" ".join(ws).replace("' ", "'"))
                for x in t.iter("inflectedHeadword"):
                    f = unicodedata.normalize("NFC", (x.text or "").strip(" .,!?"))
                    if ok_word(f):
                        forms[f.lower()].add(w.lower())
        if not ok_word(w):
            continue
        ids[e.get("id")] = w.lower()
        for f in e.iter("form"):
            for x in (f.text, f.get("nRuleForm")):
                x = unicodedata.normalize("NFC", (x or "").strip())
                if ok_word(x):
                    forms[x.lower()].add(w.lower())
        ipa = e.findtext("ipa")
        if not ipa:
            continue
        p = norm(ipa, pos, w.lower())
        if p is None:
            bad += 1
            continue
        k = (w[0].isupper(), rank.get(pos, 3))
        if w.lower() not in lemma or k < order[w.lower()]:
            lemma[w.lower()], order[w.lower()] = p, k
    for inf in ET.parse(a.tab).getroot():
        for x in inf:
            w = ids.get(x.get("id"))
            if w is None:
                continue
            for f in forms_of(x):
                f = unicodedata.normalize("NFC", f).lower()
                if ok_word(f):
                    forms[f].add(w)
                    # the n-rule: the final n drops before most consonants, and the spelling drops it too (spille mir)
                    if f.endswith("en") and len(f) > 3:
                        forms[f[:-1]].add(w)
                    elif f.endswith("nn") and len(f) > 3:
                        forms[f[:-2]].add(w)
    test = {w for w in lemma if held(w, a.held)}
    with open(os.path.join(a.out, "lb_lemma.tsv"), "w", encoding="utf8") as o, open(os.path.join(a.out, "lb_held.tsv"), "w", encoding="utf8") as h:
        for w in sorted(lemma):
            (h if w in test else o).write(f"{w}\t{lemma[w]}\n")
    # the n-rule for every headword (Garten / Gaarde, iwwerall): the written final n of -en drops before most consonants
    drop = {}
    for w in lemma:
        if w.endswith("en") and lemma[w].endswith("ən") and w not in test and w[:-1] not in lemma:
            drop[w[:-1]] = lemma[w][:-1]
    # the short words drop it too: mäin mäi, hunn hu, vun vu, keen kee
    for f in forms:
        for n in ("n", "nn"):
            if f not in lemma and f + n in forms[f] and f + n in lemma and f + n not in test and lemma[f + n].endswith("n"):
                drop[f] = lemma[f + n][:-1]
    # LOD lists no native headword in -e (that is the n-less form), so the trees would read a final -e as the silent one of
    # French loans: read the form with its n and drop it
    extra = {}
    for f in list(forms):
        if f.endswith("e") and f not in lemma and f not in drop:
            ls = {x for x in forms[f] if not x.endswith("e")}
            if ls:
                extra[f] = f + "n"
                forms[f + "n"] |= ls
    n = 0
    with open(os.path.join(a.out, "lb_forms.tsv"), "w", encoding="utf8") as o:
        for f in sorted(forms):
            if f in lemma or f in extra or f in drop:
                continue
            ls = [x for x in forms[f] if x in lemma and x not in test]
            if ls:
                # the headword closest in length and prefix
                b = min(ls, key=lambda x: (-len(os.path.commonprefix([x, f])), abs(len(x) - len(f)), x))
                o.write(f"{f}\t{b}\n")
                n += 1
    with open(os.path.join(a.out, "lb_text.txt"), "w", encoding="utf8") as o:
        o.write("\n".join(dict.fromkeys(text)) + "\n")
    print(f"{len(lemma)} headwords with IPA ({bad} with other symbols), {len(test)} held out, {n} inflected forms, {len(set(text))} sentences", file=sys.stderr)
    bins = os.path.join(ROOT, "target", "release")
    if os.path.exists(os.path.join(bins, "train_l2s")):
        f = lambda x: os.path.join(a.out, x)
        opts = ["--trees", "9", "--gain", "3", "--bag", "100", "--feat", "40", "--vowels", "aeiouyäëéèêöüôûâîïáàóòúùœæå"]
        run = lambda *x: subprocess.run([os.path.join(bins, x[0]), *x[1:]], check=True)
        # 1. trees on the headwords; 2. they read the inflected forms, with the headword's sounds kept where the letters
        # are the same; 3. trees on both, and the words of both they misread
        run("train_l2s", f("lb_lemma.tsv"), f("lb_lemma.l2s"), *opts, "--forms", f("lb_forms.tsv"), "--forms-out", f("lb_forms_ipa.tsv"))
        with open(f("lb_words.tsv"), "w", encoding="utf8") as o:
            read = dict(l.rstrip("\n").split("\t") for x in ("lb_lemma.tsv", "lb_forms_ipa.tsv") for l in open(f(x), encoding="utf8"))
            for x, xn in extra.items():
                if read.get(xn, "").endswith("ən"):
                    drop[x] = read[xn][:-1]
            read = {**drop, **read}
            o.writelines(f"{w}\t{p}\n" for w, p in sorted(read.items()))
        run("train_l2s", f("lb_words.tsv"), f("lb.l2s"), *opts, "--exceptions", f("lb_exc.tsv"), "--test", f("lb_held.tsv"))
        run("build_lex", f("lb_exc.tsv"), f("lb.lex"))


if __name__ == "__main__":
    main()
