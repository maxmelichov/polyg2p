"""A test list for tools/eval_rules.py out of two word lists of one language that are joined by meaning: words in the spelling with English glosses, and
transcriptions with English glosses. For languages where no source has both.

usage: uv run tools/concept_gold.py OUT.tsv SPELLED IPA

SPELLED, IPA   gloss TAB form files, or  DATASET:LANGUAGE[:COLUMN]  for cldf/forms.csv of a clone from github.com/lexibank under
               --clones (columns Value, Form, Segments ...), or a .jsonl of a Wiktionary extract with the fields w (word) and g (glosses).

Two forms are joined when a gloss is the same (without "to", "the", brackets) and the first two consonants are of the same broad class
(labial, dental, sibilant, velar, nasal, liquid). That keeps out different words with one meaning; it is coarse on purpose and knows nothing
of the rule file, so that wrong readings inside a class, wrong vowels and missing sounds still count as errors.
"""
import argparse
import csv
import json
import os
import re
import unicodedata

CLASS = {}
for k, v in {"P": "pbfvɸβʋwɓʙпбфвўуपफबभ", "T": "tdθðʈɖɗтдतथदधटठडढ", "S": "szʃʒʂʐɕʑcčšžʦʧʣʤçțсзшжчщцџचछजझशषस", "K": "kgɡqxχɣʁɢħʕɟɠкгхқғकखगघ", "M": "mмम", "N": "nŋɲɳñнңनणञङ", "R": "rlɾɽɹɻʎɭɫɬʀрлरलळ"}.items():
    CLASS.update(dict.fromkeys(v, k))
DIGRAPH = [("sh", "š"), ("ch", "č"), ("zh", "ž"), ("ng", "ŋ"), ("dʒ", "ž"), ("tʃ", "č"), ("ts", "s"), ("dz", "s"), ("tɕ", "č"), ("dʑ", "ž"), ("дж", "ж")]


def skeleton(s):
    s = "".join(c for c in unicodedata.normalize("NFD", s.lower()) if not unicodedata.combining(c) or c in "̃̌")
    s = unicodedata.normalize("NFC", s).replace("͡", "")
    for a, b in DIGRAPH:
        s = s.replace(a, b)
    out = []
    for c in s:
        k = CLASS.get(c)
        if k and c not in "wўуw" and (not out or out[-1] != k):
            out.append(k)
    return "".join(out[:2])


def glosses(g):
    g = re.sub(r"\([^)]*\)|\[[^\]]*\]", "", g.lower())
    for x in re.split(r"[,;/]", g):
        x = re.sub(r"^(to be|to|the|a|an|be)\s+", "", x.strip()).strip(" .!?*")
        if x and len(x.split()) < 4:
            yield x


def load(src, clones, verbs):
    if src.endswith(".jsonl"):
        for line in open(src, encoding="utf8"):
            r = json.loads(line)
            if r.get("p") == "verb" and not verbs:
                continue
            for g in r.get("g", []):
                yield g, r["w"]
    elif src.endswith(".tsv"):
        for line in open(src, encoding="utf8"):
            g, w = line.rstrip("\n").split("\t")[:2]
            yield g, w
    else:
        name, lang, col = (src.split(":") + ["Segments"])[:3]
        d = os.path.join(clones, name, "cldf")
        gl = {r["ID"]: [r["Name"], r.get("Concepticon_Gloss") or ""] for r in csv.DictReader(open(os.path.join(d, "parameters.csv"), encoding="utf8"))}
        for r in csv.DictReader(open(os.path.join(d, "forms.csv"), encoding="utf8")):
            if r["Language_ID"] == lang:
                f = r[col]
                if col == "Segments":
                    f = "".join(x.split("/")[-1] for x in f.split() if x not in "+_◦")
                for g in gl[r["Parameter_ID"]]:
                    for w in re.split("[,;]| / ", f):
                        yield g, w.strip()


def main():
    csv.field_size_limit(10**9)
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("spelled")
    ap.add_argument("ipa", nargs="+")
    ap.add_argument("--clones", default="sources/clones")
    ap.add_argument("--script", help="keep only spelled words with a letter of this Unicode script name, e.g. CYRILLIC")
    ap.add_argument("--verbs", action="store_true", help="also the verbs of the extract (left out because the headword is seldom the form a list has)")
    a = ap.parse_args()
    sp = {}
    for g, w in load(a.spelled, a.clones, a.verbs):
        if re.search(r"[\s\d()~/]", w) or w[:1] in "-–*" or w[-1:] in "-–" or a.script and not all(a.script in unicodedata.name(c, "") for c in w if c.isalpha()):
            continue
        for x in glosses(g):
            sp.setdefault(x, []).append(w)
    rows, seen = set(), 0
    for src in a.ipa:
        for g, p in load(src, a.clones, True):
            p = p.strip("/[]").replace("-", "")
            if not p or re.search(r"[\s()~*\u0400-\u04ff]", p):
                continue
            for x in glosses(g):
                for w in sp.get(x, []):
                    seen += 1
                    if skeleton(w) == skeleton(p):
                        rows.add((unicodedata.normalize("NFC", w), p))
    with open(a.out, "w", encoding="utf8") as h:
        h.writelines(f"{w}\t{p}\n" for w, p in sorted(rows))
    print(a.out, len({w for w, _ in rows}), "words,", len(rows), "pairs of", seen, "with the same meaning")


if __name__ == "__main__":
    main()
