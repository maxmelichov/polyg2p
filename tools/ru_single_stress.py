#!/usr/bin/env python3
"""Build data/ru_hom_single.tsv: forms the RUAccent homograph table lists with several stress candidates, but
that OpenRussian (CC BY-SA) and the Wiktionary extraction (kaikki.org, CC BY-SA) both list and agree on exactly ONE
stress for, across every lemma and case that spells the form. The context student must not choose among candidates
for such a form: the sentence cannot change the stress, and the student can only get it wrong (могут, быстро, гораздо,
живы, богов ...). Forms with two or more stresses in the sources (руки, ноги, дома, ...) stay with the student.

    python3 tools/ru_single_stress.py REF_DIR HOMOGRAPHS.tsv.gz data/ru_hom_single.tsv

REF_DIR holds or_adjectives.csv, or_nouns.csv, or_others.csv, or_verbs.csv (OpenRussian dump) and kaikki_ru.jsonl.
Output rows: form <TAB> stressed vowel (0-based, counting vowels) <TAB> sources that gave it.
"""
import collections
import csv
import gzip
import json
import re
import sys

VOW = "аеёиоуыэюя"


def parse(s, apostrophe):
    """'мо́гут' / "мо'гут" -> (bare form, stressed vowel index or None, vowel count)"""
    s = s.lower() if apostrophe else s.lower().replace("́", "'")
    out, idx, v = [], None, 0
    for c in s:
        if c == "'":
            if out and out[-1] in VOW:
                idx = v - 1
            continue
        out.append(c)
        if c in VOW:
            v += 1
            if c == "ё" and idx is None:
                idx = v - 1
    return "".join(out), idx, v


def main():
    ref_dir, hom_path, out_path = sys.argv[1:4]
    ref = collections.defaultdict(lambda: collections.defaultdict(set))  # form (е for ё) -> source -> {stress idx}

    def add(src, s, apostrophe=False):
        if not s or " " in s or not re.fullmatch(r"[а-яёА-ЯЁ́'\-]+", s):
            return
        b, i, n = parse(s, apostrophe)
        if n >= 2 and i is not None:
            ref[b.replace("ё", "е")][src].add(i)

    skip = {"bare", "translations_en", "translations_de", "aspect", "partner", "gender", "animate", "indeclinable", "sg_only", "pl_only"}
    for f in ("adjectives", "nouns", "others", "verbs"):
        rd = csv.reader(open(f"{ref_dir}/or_{f}.csv", encoding="utf8"), delimiter="\t")
        h = next(rd)
        for row in rd:
            for c, cell in zip(h, row):
                if c in skip or not cell:
                    continue
                for p in re.split(r"[,;]", cell):
                    add("OpenRussian", p.strip(), True)
            add("OpenRussian", row[1], True)
    for line in open(f"{ref_dir}/kaikki_ru.jsonl", encoding="utf8"):
        d = json.loads(line)
        for f in d.get("forms", []):
            t = f.get("tags", [])
            if "romanization" in t or "table-tags" in t or "inflection-template" in t:
                continue
            s = f.get("form", "")
            if "́" in s or "ё" in s.lower():
                add("Wiktionary", s)
        for ht in d.get("head_templates", []):
            m = re.match(r"([^\s•]+)", ht.get("expansion", ""))
            if m and "́" in m.group(1):
                add("Wiktionary", m.group(1))
        w = d["word"]
        if "ё" in w.lower() and " " not in w:
            add("Wiktionary", w)
    rows = []
    for line in gzip.open(hom_path, "rt", encoding="utf8"):
        w, _, v = line.rstrip("\n").partition("\t")
        if len(v.split(",")) < 2:
            continue
        r = ref.get(w.replace("ё", "е"))
        if not r:
            continue
        idx = {i for s in r.values() for i in s}
        if len(idx) == 1 and len(r) == 2:  # both sources list the form, and they agree
            rows.append((w, next(iter(idx)), "+".join(sorted(r))))
    rows.sort()
    with open(out_path, "w", encoding="utf8") as f:
        f.write("# Russian homograph-table forms with ONE stress in OpenRussian / Wiktionary (CC BY-SA); built by tools/ru_single_stress.py\n")
        f.write("# form <TAB> stressed vowel (0-based) <TAB> sources\n")
        for w, i, s in rows:
            f.write(f"{w}\t{i}\t{s}\n")
    print(len(rows), "rows", file=sys.stderr)


if __name__ == "__main__":
    main()
