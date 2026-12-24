"""The word-accuracy table of README.md and the coarse-fold table of docs/benchmarks.md, from docs/word_accuracy.tsv.

    uv run tools/readme_table.py                write both tables and the counts in README.md
    uv run tools/readme_table.py --check        exit 1 when they are out of date
    uv run tools/readme_table.py --score [CODE ...]
        score the built-in languages again with tools/eval_acc.py (all, or the ones named), then write; needs the CLI
        (cargo build --release) and the WikiPron lists in POLYG2P_SRC. Three runs per language: frequent words, all words, all words with
        the coarse fold of tools/wide_fold.py.
"""
import argparse
import collections
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TSV = os.path.join(ROOT, "docs", "word_accuracy.tsv")
README = os.path.join(ROOT, "README.md")
BENCH = os.path.join(ROOT, "docs", "benchmarks.md")
DATA = os.path.join(ROOT, "bindings", "python", "python", "polyg2p", "data")
# languages with a frequency list of their own in wordfreq; for the others it silently takes a neighbour's
FREQ = set("ar bn bs bg ca zh hr cs da nl en fi fr de el hi hu id it ja ko lv lt mk ms nb pl pt ro ru sk sl es sv tl ta tr uk vi".split())
DOC = {"ar": "docs/arabic.md", "ru": "docs/russian.md"}
# in the order of the table: name, code, what stands in the last column
NAMES = [l.split("|") for l in """English|en|`en-gb`, `en-au`, `en-nz`, `en-in`, `en-sc`, `en-ie`, `en-ca` ([accents](docs/english-accents.md))
Spanish|es|`es-419`
Italian|it|
German|de|
French|fr|
Portuguese|pt|`pt-pt` ([European](docs/results/pt-pt.md))
Dutch|nl|
Swedish|sv|
Norwegian Bokmål|nb|
Danish|da|
Afrikaans|af|
Luxembourgish|lb|
Catalan|ca|
Romanian|ro|
Latin|la|
Greek|el|
Albanian|sq|
Russian|ru|
Ukrainian|uk|
Belarusian|be|
Polish|pl|
Czech|cs|
Slovak|sk|
Slovenian|sl|
Croatian|hr|`bs`, Bosnian: same rules, no score of its own
Serbian|sr|
Macedonian|mk|
Bulgarian|bg|
Lithuanian|lt|
Latvian|lv|
Estonian|et|
Finnish|fi|
Hungarian|hu|
Turkish|tr|
Azerbaijani|az|
Kazakh|kk|
Uzbek|uz|
Mongolian|mn|
Georgian|ka|
Armenian|hy|`hyw` (Western)
Arabic (MSA)|ar|the dialects ([below](#arabic))
Hindi|hi|
Marathi|mr|
Nepali|ne|
Bengali|bn|
Punjabi|pa|
Gujarati|gu|
Tamil|ta|
Telugu|te|
Kannada|kn|
Malayalam|ml|
Sinhala|si|
Mandarin|zh|`zh-tw`
Cantonese|yue|
Korean|ko|
Vietnamese|vi|`vi-vn-x-south`, `vi-vn-x-central`
Indonesian|id|
Malay|ms|
Tagalog|tl|
Swahili|sw|
Hausa|ha|
Zulu|zu|
Xhosa|xh|
Esperanto|eo|""".splitlines()]


def read():
    r = collections.defaultdict(dict)
    if os.path.exists(TSV):
        for line in list(open(TSV, encoding="utf8"))[1:]:
            c, part, n, *v = line.rstrip("\n").split("\t")
            r[c][part] = (int(n), *(float(x) if x else None for x in v))
    return r


def score(codes, r, sets):
    for c in codes:
        for part, args in (("frequent", []), ("all", ["--all"]), ("wide", ["--all", "--wide"])):
            if part not in sets:
                continue
            t = subprocess.run(["uv", "run", "-q", os.path.join(ROOT, "tools", "eval_acc.py"), c, "--data", DATA] + args, capture_output=True, text=True).stdout
            n = re.search(r"(\d+) (?:frequent|gold) words", t)
            m = dict((k, (float(a), float(p))) for k, a, p in re.findall(r"(polyg2p|espeak)\s*:\s*word acc\s+([\d.]+)%\s+PER\s+([\d.]+)%", t))
            if n and "polyg2p" in m:
                r[c][part] = (int(n[1]), *m["polyg2p"], *m.get("espeak", (None, None)))
            print(c, part, r[c].get(part), flush=True)
        with open(TSV, "w", encoding="utf8") as h:
            h.write("code\tset\twords\tpolyg2p\tphone errors\tespeak-ng\tphone errors\n")
            for c2 in (x[1] for x in NAMES):
                for part, v in r[c2].items():
                    h.write("\t".join([c2, part] + ["" if x is None else str(x) for x in v]) + "\n")


def pct(x, other=None, bold=True):
    return "" if x is None else f"**{x:.1f}%**" if bold and (other is None or x > other + 0.049) else f"{x:.1f}%"


def tables(r):
    main = ["| Language | Code | Frequent words | espeak-ng | All words | espeak-ng | Words | Also |", "|---|---|---|---|---|---|---|---|"]
    wide = ["| Language | Code | Words | polyg2p | espeak-ng | phone errors, polyg2p | phone errors, espeak-ng |", "|---|---|---|---|---|---|---|"]
    for name, c, also in NAMES:
        d = r[c]
        n, a, _, ea, _ = d["all"]
        ea = None if ea is not None and ea < 1 else ea  # tones in another notation: not compared
        fr = d.get("frequent") if c in FREQ and d.get("frequent", (0,))[0] >= 500 else None
        doc = DOC.get(c, f"docs/results/{c}.md")
        link = f"[{name}]({doc})" if os.path.exists(os.path.join(ROOT, doc)) else name
        ef = fr and ea is not None and fr[3]
        main.append(f"| {link} | `{c}` | {pct(fr[1], ef or None) if fr else ''} | {pct(ef, bold=False) if ef else ''} | {pct(a, ea)} | {pct(ea, bold=False)} | {n:,} | {also} |")
        if ea is not None and "wide" in d:
            _, w, we, ew, ewe = d["wide"]
            wide.append(f"| {name} | `{c}` | {n:,} | {pct(w, ew)} | {pct(ew, w)} | {we:.1f}% | {ewe:.1f}% |")
    return "\n".join(main), "\n".join(wide)


def put(s, table, first):
    """The table whose head starts with `first` is replaced."""
    i = s.index(first)
    j = s.index("\n\n", i)
    return s[:i] + table + s[j:]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--score", nargs="*", metavar="CODE")
    ap.add_argument("--sets", default="frequent,all,wide", help="with --score: which of the three")
    a = ap.parse_args()
    r = read()
    if a.score is not None:
        score(a.score or [x[1] for x in NAMES], r, a.sets.split(","))
        r = read()
    t, wide = tables(r)
    s = old = open(README, encoding="utf8").read()
    s = put(s, t, "| Language | Code | Frequent words |")
    lang = open(os.path.join(ROOT, "docs", "languages.md"), encoding="utf8").read()
    n = {k: int(re.search(rf"## {k.capitalize()} \((\d+)\)", lang)[1]) for k in ("measured", "indicative", "unmeasured")}
    s = re.sub(r"\d+( more languages and scripts are plain-text files)", rf"{sum(n.values())}\1", s)
    s = re.sub(r"\d+( are measured on at\s)", rf"{n['measured']}\1", s)
    s = re.sub(r"\d+( have only a small or mixed reference, and )\d+( have none)", rf"{n['indicative']}\g<1>{n['unmeasured']}\2", s)
    b = oldb = open(BENCH, encoding="utf8").read()
    b = put(b, wide, "| Language | Code | Words | polyg2p | espeak-ng | phone errors")
    if a.check:
        sys.exit(0 if (s, b) == (old, oldb) else "the word-accuracy tables are out of date: uv run tools/readme_table.py")
    open(README, "w", encoding="utf8").write(s)
    open(BENCH, "w", encoding="utf8").write(b)


if __name__ == "__main__":
    main()
