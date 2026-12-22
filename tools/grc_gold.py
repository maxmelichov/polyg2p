"""Split the Ancient Greek gold (WikiPron grc_grek_broad.tsv) by period.

Wiktionary's module writes up to five pronunciations for a word (5th century BC Attic, 1st century AD Egyptian Koine,
4th century AD Koine, 10th century Byzantine, 15th century Constantinopolitan) and WikiPron drops the labels. The
periods are recognised by the reflexes of single letters, never by the rules under test: Attic is the only one with
pitch marks; aspirated stops stop after the 1st century; β is b, β, v; αι is ɛ until the 4th century, then e; οι and υ
are y until the 10th century, then i. A transcription that fits two periods is kept for both; words without a written
accent, and transcriptions that fit none, are left out.

usage: uv run tools/grc_gold.py OUTDIR      (POLYG2P_SRC = folder of the WikiPron file)
"""
import collections, os, re, sys, unicodedata

SRC = os.environ.get("POLYG2P_SRC", "sources")
FRIC = "ðθɣʝxçcɟɲ"
FRONT = "ειηυ"


def plain(w):
    return "".join(c for c in unicodedata.normalize("NFD", w.lower()) if not unicodedata.combining(c)).replace("ς", "σ")


def periods(w, p):
    s, q = plain(w), unicodedata.normalize("NFD", p)
    if re.search("[́̂̌]", q):
        return ["attic"]
    if not re.search("[̀́͂]", unicodedata.normalize("NFD", w)) or "ː" in q:
        return []
    has = lambda cs: any(c in q for c in cs)
    ai = "αι" in s.replace("αϊ", "") and "̈" not in unicodedata.normalize("NFD", w)
    y = "οι" in s and ai is not None and "̈" not in unicodedata.normalize("NFD", w) or re.search("(?<![αεηοω])υ", s)
    k_front = re.search(f"(?<!γ)κ(αι|οι|[{FRONT}])", s) is not None
    b = re.search("(?<!μ)β", s) is not None
    f = "φ" in s
    out = []
    early = (not y or "y" in q) and (not ai or "ɛ" in q)
    if early and not has(FRIC + "βvɸf") and ("η" not in s or "e̝" in q):
        out.append("koine1")
    late = "ʰ" not in q and "e̝" not in q and (not k_front or "c" in q) and ("δ" not in s or has("ðd"))
    if early and late and not has("vf") and (not b or "β" in q) and (not f or "ɸ" in q):
        out.append("koine4")
    if late and not has("βɸɛ") and (not b or "v" in q) and (not f or "f" in q):
        if not y or "y" in q:
            out.append("byz")
        if "y" not in q:
            out.append("byz15")
    return out


def main():
    out = collections.defaultdict(list)
    n = 0
    for line in open(os.path.join(SRC, "grc_grek_broad.tsv"), encoding="utf8"):
        w, p = line.rstrip("\n").split("\t")
        ps = periods(w, p)
        n += not ps
        for k in ps:
            out[k].append((w, p))
    for k, v in out.items():
        with open(os.path.join(sys.argv[1], f"grc_{k}.tsv"), "w", encoding="utf8") as f:
            f.writelines(f"{w}\t{p}\n" for w, p in v)
        words = len({w for w, _ in v})
        print(f"{k}: {len(v)} transcriptions of {words} words")
    print(f"left out: {n}")


if __name__ == "__main__":
    main()
