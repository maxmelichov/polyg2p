"""Adds Portugal (pt-pt) to the words of data/english_in.tsv that are not listed for Brazil (pt) and whose spelling cannot be Portuguese
(k w y, sh th ck ph gh, ee oo, a doubled consonant other than rr and ss, a last consonant other than l m n r s x z): uv run tools/english_in/portugal.py

Brazil has readings of its own for many of them (pt.rs); Portugal reads them with the sounds of src/english_in.rs, `pt-pt`.
"""
import os, re

FOREIGN = re.compile(r"[kwy]|sh|th|ck|ph|gh|ee|oo|ss$|([bcdfgjlmnpqtvz])\1|[bcdfghjpqtv]s?$|[bcdfghjlmnpqrtvz]s$")
# written so in Portuguese too, with a Portuguese reading
OWN = {"thomas", "habitat", "habitats", "ups", "won", "sons", "david"}

if __name__ == "__main__":
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "data", "english_in.tsv")
    out, n = [], 0
    for line in open(path, encoding="utf8"):
        w, _, rest = line.rstrip("\n").partition("\t")
        langs = rest.split("\t")[-1].split()
        if line[0] != "#" and not {"pt", "pt-pt"} & set(langs) and w not in OWN and FOREIGN.search(w):
            line = line.rstrip("\n") + " pt-pt\n"
            n += 1
        out.append(line)
    open(path, "w", encoding="utf8").writelines(out)
    print("added:", n)
