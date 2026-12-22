"""Write the Icelandic Pronunciation Dictionary (Grammatek / SÍM, CC BY 4.0) as WORD<tab>IPA gold for eval_rules.py.

git clone https://github.com/grammatek/iceprondict
uv run tools/is_dict.py iceprondict is_dict.tsv
uv run tools/eval_rules.py is --gold is_dict.tsv

Kept: the Icelandic words in the standard variant (clear and casual forms are alternatives); left out: foreign words,
regional variants and abbreviations.
"""
import csv, sys

src, dst = sys.argv[1:3]
ipa = {}
for line in open(f"{src}/sampa_ipa_single.tsv", encoding="utf8"):
    c = line.rstrip("\n").split("\t")
    if len(c) > 1:
        ipa[c[0]] = c[1].replace("\u030a", "\u0325")
ipa["9i"], ipa["9i:"] = "øy", "øyː"
rows = set()
with open(f"{src}/dictionaries/ice_pron_dict_complete.csv", encoding="utf8") as f:
    for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
        if r["LANG"] == "IS" and r["PRON_VARIANT"] in ("all", "standard_clear", "standard_cas") and not (r["COMMENT"] or "").startswith("skst"):
            rows.add((r["WORD"], " ".join(ipa[x] for x in r["SAMPA"].split())))
with open(dst, "w", encoding="utf8") as f:
    f.writelines(f"{w}\t{p}\n" for w, p in sorted(rows))
print(len(rows), "rows,", len({w for w, _ in rows}), "words")
