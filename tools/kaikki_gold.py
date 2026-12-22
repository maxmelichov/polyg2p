"""Gold word list with the vocalised headword from a kaikki.org extract of Wiktionary (CC BY-SA: evaluation only).

WikiPron keys its lists by page title, which has no vowel points for Syriac and Aramaic; the headword line of the entry
has them, and those of Yoruba have no tone marks. Writes `headword<TAB>ipa` lines for tools/eval_rules.py --gold.

usage: uv run tools/kaikki_gold.py EXTRACT.jsonl OUT.tsv [--tag Standard | --only Greco-Bohairic | --all] [--drop REGEX]
--tag  keep the pronunciations with this accent tag when an entry has one, else those without a tag
--only only entries with this tag (one variety of a language), page titles when there is no headword form
--all  every pronunciation, page titles when there is no headword form, without letters, affixes and phrases
--drop leave out the headwords this regular expression matches
The Yoruba gold: --all --drop 'ị|ụ|gh|gw' (letters of the Ekiti and other dialect entries)
"""
import argparse, json, re, unicodedata

OTHER = {"character", "prefix", "suffix", "infix", "symbol", "letter", "interfix", "circumfix", "proverb", "phrase"}

ap = argparse.ArgumentParser()
ap.add_argument("src")
ap.add_argument("out")
ap.add_argument("--tag")
ap.add_argument("--only")
ap.add_argument("--all", action="store_true")
ap.add_argument("--drop")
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
    if a.all:
        best = [i for i, _ in snd]
        w = re.sub(r"\s*\(.*?\)", "", w).strip()
    if not (canon or a.only or a.all) or " " in w or a.all and d.get("pos") in OTHER or a.drop and re.search(a.drop, w.lower()):
        continue
    for i in best:
        i = i.strip("[]/* ")
        if "…" not in i and not i.startswith("-"):
            rows[(w, i)] = None
with open(a.out, "w", encoding="utf8") as f:
    f.writelines(f"{w}\t{i}\n" for w, i in sorted(rows))
print(len({w for w, _ in rows}), "words", len(rows), "rows")
