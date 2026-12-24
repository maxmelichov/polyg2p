# /// script
# requires-python = ">=3.10"
# ///
"""Training rows in which a past verb stands where Arabic puts it, before its subject: كتب الولد is kataba, not kutub.

Without marks most three-letter verbs are also a noun, and formal text (UN papers, laws) has the noun nearly every time, so a
tagger learns the noun. News and stories open their sentences with the verb. The rows are made from sentences of tools/ar_msa_data.py that have
a past verb no noun looks like (أعلن الرئيس, استخدمت الشركة); the verb is replaced by a common verb of the ambiguous kind with its marks from the
Wikidata lexemes (CC0), and everything around it stays. The meaning is odd, the syntax is real.

usage: uv run tools/ar_verb_rows.py LEXEMES.jsonl SENT.jsonl.gz[,MORE.jsonl] OUT.jsonl [--n 120000]
"""
import argparse
import collections
import gzip
import json
import random
import re

MK = {"َ": "a", "ُ": "u", "ِ": "i", "ْ": "o", "ً": "F", "ٌ": "D", "ٍ": "K"}
WORD = re.compile("[ء-ي]+")
PAST = {"Q1994301", "Q124351233"}

# words that are verbs only in the dictionary, and verbs that need no subject after them
NEVER = set("بعد بعض أجل قبل مثل عدم بين غير أحد عند فقد ليس حول عبر لكن نفس حسب دون فوق ضمن رغم ثمن خلف قرب عدا زعم ضعف نعم".split())
PREP = set("قد هم في من على عن مع إلى أن أنه أنها بأن أنهم حتى هذا هذه ذلك كل بعد قبل خلال عند منذ أيضا إن ما لا لم لن أو ثم".split())


def parse(w):
    L, v, s = [], [], []
    for c in w:
        if c in MK:
            if v:
                v[-1] = MK[c]
        elif c == "ّ":
            if s:
                s[-1] = 1
        elif c not in "ٰـ":
            L.append("ا" if c == "ٱ" else c)
            v.append("-")
            s.append(0)
    return "".join(L), "".join(v), "".join(map(str, s))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("lexemes")
    ap.add_argument("sent")
    ap.add_argument("out")
    ap.add_argument("--n", type=int, default=120000)
    a = ap.parse_args()
    random.seed(3)
    verbs, other = {}, set()
    for line in open(a.lexemes, encoding="utf8"):
        _, cat, lemmas, forms, _ = json.loads(line)
        for w in lemmas if cat == "Q24905" else [w for r, _, _ in forms for w in r] + lemmas:
            if " " in w:
                continue
            L, v, s = parse(w)
            if cat != "Q24905":
                other.add(L)
            elif len(L) >= 3 and L[-1] not in "اىويةء":
                # a lemma written without its last -a gets it
                v = v[:-1] + "a"
                inner = [c for c, x, d in zip(L[:-1], v, s) if x == "-" and c not in "اوي" and d == "0"]
                if not inner:
                    verbs.setdefault(L, []).append((v, s))
    rows = []
    for f in a.sent.split(","):
        for line in (gzip.open if f.endswith(".gz") else open)(f, "rt", encoding="utf8"):
            rows.append(line)
    # how often each verb is a verb in this text: he and she forms with the marks of the lemma
    freq, she = collections.Counter(), {L + "ت": L for L in verbs}
    for line in rows:
        t, r = line[7 : line.index("\", \"v\"")], None
        if "\\" in t:
            continue
        for m in WORD.finditer(t):
            w = m.group()
            L = w if w in verbs else she.get(w)
            if L is None or len(L) != 3:
                continue
            r = r or json.loads(line)
            v = r["v"][m.start() : m.start() + 3]
            if any(v[:2] == x[:2] for x, _ in verbs[L]) and (v[2] == "a" or L != w):
                freq[L] += 1
    # the verbs to put in: three letters, a noun by the same letters, seen in the text; form I is a_a a_i, the rest is form II
    put = {}
    for L, vs in verbs.items():
        if len(L) != 3 or L not in other or freq[L] < 4 or L in NEVER:
            continue
        one = [x for x in dict.fromkeys(vs) if x[1] == "000" and x[0][0] == "a" and x[0][1] in "ai"]
        two = [x for x in dict.fromkeys(vs) if x[1] == "010" and x[0] == "aaa"]
        if one:
            put[L] = (one[0], freq[L] ** 0.5)
        elif two:
            put[L] = (two[0], 0.5 * freq[L] ** 0.5)
    names, weights = list(put), [put[x][1] for x in put]
    clear = {L for L in verbs if L not in other and len(L) >= 4 or L in ("قال", "أكد", "أعلن", "أوضح", "أشار", "بدأ", "أضاف")} - {"أصبح", "أمسى", "أوشك", "استمر", "تمكن"}
    print(len(verbs), "verbs,", len(put), "put in:", " ".join(sorted(put, key=lambda x: -put[x][1])[:60]), "| in place of", len(clear))
    st, out = collections.Counter(), []
    random.shuffle(rows)
    for line in rows:
        t = line[7 : line.index('", "v"')]
        hit = None
        for m in WORD.finditer(t):
            w = m.group()
            for p in ("", "و", "ف"):
                x = w[len(p) :]
                if not w.startswith(p):
                    continue
                if x in clear:
                    hit = (m.start() + len(p), m.end(), "")
                elif x.endswith("ت") and x[:-1] in clear:
                    hit = (m.start() + len(p), m.end(), "t")
                if hit:
                    break
            if hit:
                break
        if not hit:
            continue
        r = json.loads(line)
        i, j, k = hit
        if "\\" in t or r["t"] != t or (k == "" and r["v"][j - 1] != "a") or (k == "t" and r["v"][j - 1] != "o"):
            st["not a past verb here"] += 1
            continue
        # its subject follows, nearly always with the article
        nxt = WORD.match(t, j + 1)
        if not nxt or t[j] != " " or nxt.group() in PREP or nxt.group()[0] in "بليو" or not nxt.group().startswith("ال") and random.random() < 0.7:
            st["no subject"] += 1
            continue
        L = random.choices(names, weights)[0]
        v, s = put[L][0]
        if k:
            L, v, s = L + "ت", v + "o", s + "0"
        n = len(L)
        for key, new in (("t", L), ("v", v), ("s", s), ("w", "-" * n), ("p", "9" * n), ("q", "9" * n), ("c", "." * n)):
            if key in r:
                r[key] = r[key][:i] + new + r[key][j:]
        if len(r["t"]) > 190:
            continue
        r["src"] = "verb"
        # half of the rows start at the verb, as a headline or a news lead does
        if i and random.random() < 0.5:
            for key in "tvswpqc":
                if key in r:
                    r[key] = r[key][i:]
        st["fem" if k else "masc"] += 1
        out.append(r)
        if len(out) >= a.n:
            break
    with open(a.out, "w", encoding="utf8") as f:
        for r in out:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    print(len(out), dict(st))


if __name__ == "__main__":
    main()
