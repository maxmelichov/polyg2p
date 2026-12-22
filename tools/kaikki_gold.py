"""Gold word list with the vocalised headword from a kaikki.org extract of Wiktionary (CC BY-SA: evaluation only).

WikiPron keys its lists by page title, which has no vowel points for Syriac and Aramaic; the headword line of the entry
has them. Writes `headword<TAB>ipa` lines for tools/eval_rules.py --gold.

usage: uv run tools/kaikki_gold.py EXTRACT.jsonl OUT.tsv [--tag Standard | --only Greco-Bohairic]
--tag  keep the pronunciations with this accent tag when an entry has one, else those without a tag
--only only entries with this tag (one variety of a language), page titles when there is no headword form
"""
import argparse, json, unicodedata

ap = argparse.ArgumentParser()
ap.add_argument("src")
ap.add_argument("out")
ap.add_argument("--tag")
ap.add_argument("--only")
a = ap.parse_args()
rows = {}
for line in open(a.src, encoding="utf8"):
    d = json.loads(line)
    canon = [f["form"] for f in d.get("forms", []) if "canonical" in f.get("tags", [])]
    w = unicodedata.normalize("NFC", canon[0] if canon else d["word"]).strip()
    snd = [(s["ipa"], s.get("tags") or []) for s in d.get("sounds", []) if s.get("ipa")]
    best = [i for i, t in snd if a.tag and a.tag in t] or [i for i, t in snd if not t]
    if a.only:
        best = [i for i, t in snd if t == [a.only]]
    if not (canon or a.only) or " " in w:
        continue
    for i in best:
        i = i.strip("[]/* ")
        if "…" not in i and not i.startswith("-"):
            rows[(w, i)] = None
with open(a.out, "w", encoding="utf8") as f:
    f.writelines(f"{w}\t{i}\n" for w, i in sorted(rows))
print(len({w for w, _ in rows}), "words", len(rows), "rows")
