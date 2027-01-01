"""Takes the words of native.txt (words of the language itself) out of data/english_in.tsv: uv run tools/english_in/native.py"""
import os
here = os.path.dirname(os.path.abspath(__file__))
own = {l.split()[0]: set(l.split()[1:]) for l in open(here + "/native.txt")}
path = here + "/../../data/english_in.tsv"
out, n = [], 0
for line in open(path):
    if line[0] == "#":
        out.append(line)
        continue
    w, sounds, langs = line.rstrip("\n").split("\t")
    keep = [l for l in langs.split() if w not in own.get(l, ())]
    n += len(langs.split()) - len(keep)
    if keep:
        out.append(f"{w}\t{sounds}\t{' '.join(keep)}\n")
open(path, "w").writelines(out)
print("taken out:", n)
