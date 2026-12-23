# /// script
# requires-python = ">=3.10"
# ///
"""Training rows of the Pashto reading model (tools/train_reader.py) from the Open Pashto-English Dictionary (CC BY 4.0,
https://doi.org/10.5281/zenodo.17487678, the XML file):
  - its headwords, spelling variants and inflected forms, with the transcription aligned to the letters (tools/ps_align.py);
  - the regular endings of nouns, adjectives and verbs put on them (the dictionary has mostly base forms), after the paradigms of
    A. B. David, Descriptive Grammar of Pashto and its Dialects (2014), as tabled in Wikipedia "Pashto grammar";
  - the function words of tools/ps_readings.txt;
  - Common Voice sentences (CC0) with these readings: ambiguous and unknown words are null (not trained).
Words whose sha256 is 0 mod 5 are held out with all their forms and spelling variants, those with 1 mod 25 are the development part.
Out: words.jsonl, rows.jsonl, lex.json, test.tsv, dev.tsv in OUT.   usage: uv run tools/ps_rows.py OPED.xml CV.txt OUT [--all]
(the shipped ps.g2p was trained on rows made before another spelling of a held-out word was removed as well: docs/results/ps.md)
--all holds nothing out and writes only lex.json: the lexicon of the word list (tools/ps_list.py), not of the model.
ps.g2p: tools/train_reader.py --d 128 --layers 4 --ff 384 --epochs 40 --ema 0.998 --drop 0.15 --seed 1 --lr 2e-3, then tools/reader_names.py ps_align"""
import collections
import hashlib
import json
import os
import random
import re
import sys
import xml.etree.ElementTree as ET

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ps_align import CONS, LETTERS, align, norm, phones, spell  # noqa: E402

A = "\u0301"
VS = "aɑəeiou"


def h(w):
    return int(hashlib.sha256(w.encode()).hexdigest(), 16)


def fold(w):
    """The word without the spelling choices that leave it the same word: ي ی ې, آ ا, ئ ي, ۀ ه."""
    return w.translate(str.maketrans("یېےئآأۀ", "يييياا" + "ه")).replace("ء", "")


def un(p):
    return [x.replace(A, "") for x in p]


def stressed(p):
    """p with a stress mark: the only vowel has it."""
    v = [k for k, x in enumerate(p) if x[0] in VS]
    if len(v) == 1 and A not in p[v[0]]:
        p = p[:]
        p[v[0]] += A
    return p


def forms(w, p, pos, given):
    """(spelling, phones) of the regular inflected forms."""
    out = []

    def add(sw, sp, e, ep):
        ep = phones(ep)
        out.append((sw + e, (un(sp) if any(A in x for x in ep) else sp) + ep))

    end, L = p[-1].replace(A, ""), p[-1]
    acc = A if A in L else ""
    if pos.startswith("n-m") or pos == "m":
        if end == "y" and p[-2][0] == "a" and w[-1] in "یي":
            s, sw, a = p[:-2], w[:-1], A if A in p[-2] else ""
            add(sw, s, "ي", "i" + a), add(sw, s, "و", "o" + a), add(sw, s, "يان", "iyā́n"), add(sw, s, "يانو", "iyā́no"), add(sw, s, "يو", "íyo" if a else "yo")
        elif end not in VS and w[-1] not in "ه":
            for e, ep in (("ونه", "úna"), ("ونو", "úno"), ("ان", "ā́n"), ("انو", "ā́no"), ("ه", "a"), ("و", "o")):
                add(w, p, e, ep)
        elif end == "ə" and w[-1] == "ه":
            s, sw = p[:-1], w[:-1]
            if len(s) > 1 and s[-2][0] == "ɑ" and sw[-2:-1] == "ا":  # wādə́, wadúna
                s, sw = s[:-2] + ["a"] + s[-1:], sw[:-2] + sw[-1:]
            for e, ep in (("ونه", "úna"), ("ونو", "úno"), ("ان", "ā́n"), ("انو", "ā́no")):
                add(sw, s, e, ep)
        elif end == "i":
            add(w[:-1], p[:-1], "يان", "yā́n"), add(w[:-1], p[:-1], "يانو", "yā́no")
        elif end == "ɑ":
            add(w, p, "يان", "yā́n"), add(w, p, "يانو", "yā́no"), add(w, p, "ګان", "gā́n"), add(w, p, "ګانو", "gā́no")
        elif end in "uo":
            add(w, p, "ګان", "gā́n"), add(w, p, "ګانو", "gā́no")
        elif end == "a" and w[-1] == "ه":
            add(w[:-1], p[:-1], "ه", "ə́"), add(w[:-1], p[:-1], "و", "ó"), add(w[:-1], p[:-1], "انه", "ānə́")
    elif pos.startswith("n-f") or pos == "f":
        if end == "a" and w[-1] == "ه":
            s, sw = p[:-1], w[:-1]
            add(sw, s, "ې", "e" + acc), add(sw, s, "ي", "i" + acc), add(sw, s, "و", "o" + acc)
        elif end == "y" and w[-1] == "ۍ":
            add(w[:-1], p[:-2], "يو", "ə́yo"), add(w[:-1], p[:-2], "يانې", "iyā́ne")
        elif end == "i" and w[-1] == "ي":
            add(w[:-1], p[:-1], "ۍ", "ə́y"), add(w[:-1], p[:-1], "يو", "ə́yo"), add(w[:-1], p[:-1], "ياني", "iyā́ni")
        elif end == "ɑ":
            add(w, p, "وې", "we"), add(w, p, "وو", "wo"), add(w, p, "ګانې", "gā́ne"), add(w, p, "ګانو", "gā́no")
        elif end not in VS:
            add(w, p, "ې", "e"), add(w, p, "و", "o"), add(w, p, "ي", "i")
        elif end == "o":
            add(w, p, "ګانې", "gā́ne"), add(w, p, "ګانو", "gā́no"), add(w, p, "وې", "we")
    elif pos.startswith("ad") and pos != "adv" and not pos.startswith("adv"):
        if end == "y" and p[-2][0] == "a" and w[-1] in "یي":
            s, sw, a = p[:-2], w[:-1], A if A in p[-2] else ""
            add(sw, s, "ي", "i" + a), add(sw, s, "و", "o" + a)
            add(sw, s, "ۍ", "ə́y") if a else add(sw, s, "ې", "e")
        elif end == "ə" and w[-1] == "ه":
            add(w[:-1], p[:-1], "ې", "é"), add(w[:-1], p[:-1], "و", "ó")
        elif end not in VS and w[-1] != "ه" and "feminine" not in given:
            add(w, p, "ه", "a"), add(w, p, "ې", "e"), add(w, p, "و", "o"), add(w, p, "ي", "i")
    elif pos.startswith("v") and p[-2:] == ["ə" + A, "l"] and w[-1] == "ل" and len(w) > 2:
        s, sw = p[:-2], w[:-1]
        past = [("م", "ə́m"), ("ې", "é"), ("و", "ú"), ("ئ", "ə́y"), ("لم", "ə́ləm"), ("له", "ə́la"), ("لې", "ə́le"), ("لو", "ə́lo"), ("لی", "ə́lay"), ("لي", "ə́li"),
                ("لای", "ə́lāy"), ("ونکی", "únkay"), ("ونکي", "únki"), ("ونکې", "únke"), ("ونکو", "únko")]
        for e, ep in past:
            add(sw, s, e, ep)
        pre = []  # present stems: (spelling, phones, endings are stressed)
        if s[-2:] == ["a", "w"] and sw[-1] == "و":
            out.append((sw[:-1] + "اوه", s[:-2] + phones("āwə́")))
            pre.append((sw, s, A))
        elif s[-2:] == ["e", "d"] and sw[-2:] == "ېد":
            add(sw, s, "ه", "ə́")
            pre.append((sw[:-1] + "ږ", s[:-2] + ["e" + A, "ʐ"], ""))
        else:
            add(sw, s, "ه", "ə́")
            if "present" not in given:
                pre.append((sw, s, A))
        for tw, tp, a in pre:
            for e, ep in (("م", f"ə{a}m"), ("ې", f"e{a}"), ("ي", f"i{a}"), ("و", f"u{a}"), ("ئ", f"ə{a}y"), ("ه", f"a{a}")):
                add(tw, tp, e, ep)
        # the perfective: w- with the stress
        if s[0] not in VS and w[0] != "و":
            for tw, tp, es in [(sw, s, (("م", "əm"), ("ه", "ə"), ("ل", "əl"), ("له", "əla"), ("لې", "əle")))] + [(x, un(y), (("ي", "i"), ("م", "əm"), ("و", "u"), ("ئ", "əy"), ("ه", "a"))) for x, y, _ in pre]:
                for e, ep in es:
                    out.append(("و" + tw + e, ["w", "ə" + A] + un(tp) + phones(ep)))
    return out


def persons(w, p):
    """The persons of a present given in the third, and its perfective."""
    if w[-1] not in "يی" or p[-1][0] != "i":
        return []
    a = A if A in p[-1] else ""
    s, sw, out = p[:-1], w[:-1], []
    for e, ep in (("م", f"ə{a}m"), ("ې", f"e{a}"), ("ي", f"i{a}"), ("و", f"u{a}"), ("ئ", f"ə{a}y"), ("ه", f"a{a}")):
        out.append((sw + e, s + phones(ep)))
        if s[0] not in VS and sw[0] not in "وا":
            out.append(("و" + sw + e, ["w", "ə" + A] + un(s + phones(ep))))
    return out


def main():
    xml, cv, B = sys.argv[1:4]
    full = "--all" in sys.argv
    os.makedirs(B, exist_ok=True)
    st = collections.Counter()
    stems = []  # presents in the third person
    ent = []  # (pos, weight, headword, phones, [(form, phones)])
    for e in ET.parse(xml).getroot():
        g = lambda x, t: (x.findtext(t) or "").strip()  # noqa: E731
        w, p, pos = norm(g(e, "headword")), phones(g(e, "trans")), g(e, "partOfSpeech")
        if not p or not w or len([x for x in p if x[0] in VS]) == 0:
            st["no transcription"] += 1
            continue
        rare = re.search("dialect|regional|obsolete|rare|Eastern|Western|Afridi", " ".join(g(x, "meta") for x in [e, *e.findall("sense")[:1]])) is not None
        weight = (len(e.findall("sense")) + len(e.findall(".//example"))) * (.2 if rare else 1)
        fs, given = [], set()
        for x in e.findall("alts"):
            fs.append((norm(g(x, "alt-a")), phones(g(x, "alt-t"))))
        for x in e.findall("inflected/*"):
            given.add(x.tag)
            fs.append((norm(g(x, "source")), phones(g(x, "trans"))))
        for x in e.findall("inflected/present"):
            if phones(g(x, "trans")):
                stems.append((norm(g(x, "source")), stressed(phones(g(x, "trans")))))
        ent.append((pos, weight, w, stressed(p), [(a, stressed(b)) for a, b in fs if a and b], given))
    hand, sec = {}, ""
    for line in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "ps_readings.txt"), encoding="utf8"):
        if line[0] == "@":
            sec = line.strip()
        elif line.strip() and line[0] != "#":
            w, t = line.split("#")[0].split(None, 1)
            if sec:
                stems.append((norm(w), stressed(phones(t.strip()))))
            else:
                for x in (norm(w), re.sub("ی(?=.)", "ي", norm(w))):
                    hand[x] = phones(t.strip())
    held = {fold(x) for _, _, w, _, _, _ in ent for x in w.split() if h(x) % 5 == 0} | {fold(x) for _, _, w, _, _, _ in ent if h(w) % 5 == 0 for x in [w]}
    devf = {fold(w) for _, _, w, _, _, _ in ent if h(w) % 25 == 1} - held
    if full:
        held, devf = set(), set()

    def away(a):
        return not full and (h(a) % 5 == 0 or fold(a) in held or fold(a) in devf)

    cand = collections.defaultdict(list)  # word -> [(rank, weight, source, phones, labels)]
    test, dev = {}, {}

    def put(w, p, rank, weight, src, out):
        if out is not None:
            out.setdefault(w, set()).add((" ".join(p), src))
            return
        if any(c != " " and c not in LETTERS for c in w):
            st["letters"] += 1
            return
        r = align(w, p)
        if r is None or r[1] > 1.45:
            st["not aligned " + src] += 1
            return
        cand[w].append((rank, -weight, src, tuple(p), r[0]))

    for pos, weight, w, p, fs, given in ent:
        part = test if any(fold(x) in held for x in [w, *w.split()]) else dev if fold(w) in devf else None
        if part is None or " " not in w:
            put(w, p, 0, weight, "word", part)
        for a, b in fs:
            if part is not None or not full and h(a) % 5 == 0 or any(fold(x) in held for x in a.split()):
                if " " not in a and a != w and (part is None or part is test):
                    test.setdefault(a, set()).add((" ".join(b), "form" if part is None else "form of a held-out word"))
            else:
                put(a, b, 1, weight, "form", None)
        if part is None and " " not in w:
            for a, b in forms(w, p, pos, given):
                if not away(a):
                    put(a, b, 2, weight, "ending", None)
    for w, p in stems:
        for a, b in [(w, p), *persons(w, p)]:
            if not away(a):
                put(a, b, 1 if a == w else 2, 1, "verb", None)
    lex, amb = {}, set()
    for w, c in cand.items():
        c.sort(key=lambda x: (x[0], x[1]))
        lex[w] = c[0]
        top = {x[3] for x in c if x[0] == c[0][0] and (c[0][0] or x[2] == "word")}
        if len(top) > 1:
            amb.add(w)
        # a base form that is spelled as an ending of another word stays one reading
    for w, p in hand.items():
        r = align(w, p)
        assert r, w
        lex[w] = (-1, 0, "hand", tuple(p), r[0])
        amb.discard(w)
        test.pop(w, None), dev.pop(w, None)
    # another spelling of a word held out is not trained either (ي ی ې are typed for each other)
    out = {fold(w) for part in (test, dev) for w in part}
    for w in [w for w, v in lex.items() if v[2] != "hand" and fold(w) in out]:
        del lex[w]
    for part in (test, dev):  # an inflected form of a held-out word may be a word of its own that was trained
        for w in [w for w in part if w in lex]:
            del part[w]
    json.dump({w: [v[2], " ".join(v[3]), spell(w, v[4]), w in amb, -v[1]] for w, v in lex.items()}, open(B + "/lex.json", "w"), ensure_ascii=False, indent=0)
    if full:
        print("lexicon", len(lex), "ambiguous", len(amb & set(lex)))
        return
    for name, part in (("test", test), ("dev", dev)):
        with open(f"{B}/{name}.tsv", "w", encoding="utf8") as f:
            for w, rs in sorted(part.items()):
                f.write(w + "\t" + " | ".join(sorted(r for r, _ in rs)) + "\t" + min(s for _, s in rs) + "\n")
    rng = random.Random(1)

    def respell(w, lab):
        """The word as people also type it: ي and ی, ې as ي or ی, ګ as گ, ۀ for a final ه that is ə, ئ, آ."""
        out = []
        z, y, k = rng.random(), rng.random(), rng.random()
        for i, (c, l) in enumerate(zip(w, lab)):
            last = i + 1 == len(w) or w[i + 1] == " "
            if c in "يی" and not last:
                c = "ی" if z < .6 else "ي"
            elif c == "ې" and not last and y < .25:
                c = "ی" if z < .6 else "ي"
            elif c == "ی" and last and y < .1:
                c = "ے" if y < .07 else "ي"
            elif c == "ي" and last and y < .06:
                c = "ی"
            elif c == "ې" and last and y < .04:
                c = "ے"
            elif c == "ګ" and k < .3:
                c = "گ"
            elif c == "ه" and last and l[0][:1] == "ə" and y < .15:
                c = "ۀ"
            elif c == "آ" and k > .8:
                c = "ا"
            out.append(c)
        return "".join(out)

    def row(t, lab, k):
        return json.dumps({"t": t, "c": [x[0] for x in lab], "v": [x[1] for x in lab], "g": "0" * len(lab), "k": k}, ensure_ascii=False) + "\n"

    n = collections.Counter()
    ws = list(lex)
    share = {"word": 3, "form": 2, "ending": 1, "hand": 6, "verb": 2}
    with open(B + "/words.jsonl", "w", encoding="utf8") as f:
        for w in ws:
            v = lex[w]
            for _ in range(share[v[2]]):
                f.write(row(respell(w, v[4]), v[4], 1))
                n[v[2]] += 1
    # runs of words as sentences, and real sentences
    pool = {s: [w for w in ws if lex[w][2] == s] for s in share}
    with open(B + "/rows.jsonl", "w", encoding="utf8") as f:
        for _ in range(45000):
            t, lab = "", []
            for k in range(rng.randint(2, 14)):
                s = rng.choices(("hand", "word", "form", "ending", "verb"), (6, 6, 2, 6, 1))[0]
                w = rng.choice(pool[s])
                x = respell(w, lex[w][4])
                if t:
                    sep = "، " if rng.random() < .06 else " "
                    t += sep
                    lab += [("", "")] * len(sep)
                t += x
                lab += lex[w][4]
            e = rng.choice(".۔.؟!") if rng.random() < .8 else ""
            f.write(row(t + e, lab + [("", "")] * len(e), 1))
            n["run"] += 1
        # numbers, alone and with the ending of the ordinal (۱۴م, ۲مه)
        ends = [("م", [("=", "")]), ("مه", [("=", ""), ("a", "")]), ("مې", [("=", ""), ("e", "")]), ("مو", [("=", ""), ("o", "")])]
        for _ in range(3000):
            t, lab = "", []
            for k in range(rng.randint(1, 5)):
                if k:
                    t, lab = t + " ", lab + [("", "")]
                if rng.random() < .4:
                    d = str(rng.randint(1, rng.choice((9, 99, 2030, 99999))))
                    d = d if rng.random() < .4 else d.translate(str.maketrans("0123456789", "۰۱۲۳۴۵۶۷۸۹"))
                    e, l = rng.choice(ends) if rng.random() < .5 else ("", [])
                    t, lab = t + d + e, lab + [("", "")] * len(d) + l
                else:
                    w = rng.choice(pool[rng.choice(("hand", "word", "ending"))])
                    t, lab = t + respell(w, lex[w][4]), lab + lex[w][4]
            f.write(row(t, lab, 1))
        tok = known = 0
        for line in open(cv, encoding="utf8"):
            s = norm(line)
            lab = []
            for m in re.finditer("[" + "".join(LETTERS) + "]+|.", s):
                x = m.group()
                if x[0] not in LETTERS:
                    lab.append(("", ""))
                    continue
                tok += 1
                v = lex.get(x) or lex.get(re.sub("ی(?=.)", "ي", x))
                if v and x not in amb:
                    known += 1
                    lab += v[4]
                else:
                    lab += [(None, None)] * len(x)
            if any(x[0] for x in lab):
                for _ in range(3):
                    f.write(row(s, lab, 1))
                n["sentence"] += 1
    print(dict(st), "\n", dict(n), "lexicon", len(lex), "ambiguous", len(amb), "test", len(test), "dev", len(dev), f"tokens of the sentences known {known}/{tok}")


if __name__ == "__main__":
    main()
