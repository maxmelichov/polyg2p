"""Training rows for the context model beside a user-built uk_accents.lex (tools/uk_ctx_train.py).

NOT SHIPPED, like tools/uk_build_lex.py: both the dictionary and the stress marks of the corpus are of unclear licence. The
recogniser that marked the corpus was trained on Common Voice text stressed with ukrainian-word-stress and ukrainian-accentor
(README of lang-uk/ukrainian-tts-preprocessing).

usage: uk_ctx_rows.py stress.trie tags.py voa_stressed_cleaned_data.csv out.jsonl counts.json

Text and spoken stress: Voice of America (public domain), stress marked by a speech recogniser that heard the recordings, from
lang-uk/ukrainian-tts-preprocessing (Apache-2.0). Dictionary: the trie of lang-uk/ukrainian-word-stress (MIT).
A word the dictionary gives one stress keeps it (low weight); a word with several takes the spoken one if the dictionary
allows it (high weight, listed in `hm`); an unknown word takes the spoken one.
"""
import csv, json, os, random, re, sys
from uk_build_lex import Trie, V



def closed_class():
    """pronouns, adverbs, particles, auxiliaries: the hand-written table of src/uk.rs, where the recogniser's marks are poor"""
    src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src", "uk.rs"), encoding="utf8").read()
    src = src[src.index("CLOSED: &[") :]
    return {w: int(k) for w, k in re.findall(r'\("([^"]+)", (\d)\)', src[: src.index("];")])}


def lines(voa):
    for r in csv.DictReader(open(voa, encoding="utf8")):
        yield re.findall(r"[а-щьюяґєії'+]+|[^\sа-щьюяґєії'+]+", re.sub("[’ʼ`]", "'", r["labels"].lower()))


def main():
    trie, tags, voa, out, counts = sys.argv[1:6]
    d = Trie(trie, tags)
    closed = closed_class()
    cnt = {}
    for line in lines(voa):
        for tok in line:
            if tok.count("+") == 1 and sum(c in V for c in tok) > 1:
                c = cnt.setdefault(tok.replace("+", ""), {})
                k = sum(x in V for x in tok[: tok.index("+")])
                c[k] = c.get(k, 0) + 1
    json.dump(cnt, open(counts, "w", encoding="utf8"), ensure_ascii=False)
    seen, rows = set(), []
    for line in lines(voa):
        t, s, w, hm = "", "", "", []
        for tok in line:
            word = "+" in tok or tok[0].isalpha()
            p = tok.replace("+", "") if word else tok
            if t and (word or t[-1] in "–—"):
                t, s, w = t + " ", s + "-", w + "0"
            lab, wt = "-" * len(p), "0" * len(p)
            vs = [i for i, c in enumerate(p) if c in V]
            if word and len(vs) > 1 and "-" not in p:
                spoken = tok.index("+") if tok.count("+") == 1 else None  # position of the vowel after the mark
                spoken = spoken if spoken in vs else None
                opts = d.options(p)
                if p in closed and closed[p] < len(vs):
                    opts = {len(vs) - 1 - closed[p]}
                k, x = None, 1
                if opts and len(opts) == 1:
                    k = next(iter(opts))
                    x = 1
                elif opts:
                    cands = sorted(vs[i] for i in opts if i < len(vs))
                    if spoken in cands:
                        hm.append([len(t), len(p), cands, spoken])
                        k, x = vs.index(spoken), 5
                elif spoken is not None:
                    k, x = vs.index(spoken), 2
                if k is not None and k < len(vs):
                    lab = "".join("1" if i == vs[k] else "0" for i in range(len(p)))
                    wt = str(x) * len(p)
            t, s, w = t + p, s + lab, w + wt
        if len(t) > 12 and t not in seen:
            seen.add(t)
            rows.append({"t": t, "s": s, "y": "-" * len(t), "w": w, "hm": hm, "yh": []})
    random.seed(0)
    random.shuffle(rows)
    with open(out, "w", encoding="utf8") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    print(len(rows), "rows,", sum(len(r["hm"]) for r in rows), "ambiguous words,", sum(len(r["t"]) for r in rows), "characters")


if __name__ == "__main__":
    main()
