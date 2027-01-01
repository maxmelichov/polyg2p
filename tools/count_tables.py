"""Builds the tables of data/ that hold counts over Wiktionary (WikiPron, kaikki.org) again, or checks them.

    uv run tools/count_tables.py --check [INPUTS] [--left]         the tables that ship: counted from all words
    uv run tools/count_tables.py --write [INPUTS] [--left]
    uv run tools/count_tables.py --held-out DIR [INPUTS] [--left]  the same without the test words (tools/test_words.py), into DIR

INPUTS: --petrocchi DIR (the text of Petrocchi's dictionary, tools/it_petrocchi.py) for Italian; --kaikki-uk kaikki.org-dictionary-Ukrainian.jsonl
(320 MB) and --hrinchenko-uk all.tsv (tools/uk_hrinchenko.py build) for Ukrainian. Tables without their input are passed over. POLYG2P_SRC is the folder
with the WikiPron files (default: sources/).

What ships knows every word; what is scored must not. So no score comes from the tables of data/: tools/held_out_build.py builds the program with the
tables of --held-out. Those of --left are learned against what polyg2p says with the tables above them, so they run cargo, come last, and for
--held-out are learned in a copy of the source (target/held_out_src). --check ends with status 1 when a table differs, also when one
of the two Ukrainian tables counted from Wiktionary is not the file of version 0.3.0 (PUBLISHED): nothing is added to them until
tools/uk_stress_limited.py replaces them.
"""
# /// script
# requires-python = ">=3.10"
# dependencies = ["wordfreq"]
# ///
import argparse
import importlib.util
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from test_words import is_test  # noqa: E402

ROOT = os.path.dirname(HERE)
DATA = os.path.join(ROOT, "data")
TREE = os.path.join(ROOT, "target", "held_out_src")
if importlib.util.find_spec("wordfreq") is None:  # pt_open.py would count without weights and the table would differ
    sys.exit("count_tables.py needs wordfreq: uv run --with wordfreq tools/count_tables.py ...")
SRC = os.path.abspath(os.environ.get("POLYG2P_SRC", os.path.join(ROOT, "sources")))
LEFT = ("it", "pt", "pt-pt")
WORDS = ("it_petrocchi.tsv", "uk_hrinchenko.tsv")  # single words of public-domain dictionaries: without the test words in the held-out tables

# the files of version 0.3.0, sha256
PUBLISHED = {
    "uk_stem.tsv": "a3971a3fa94270ae5b112566ebd1a7e6d31552fc775ce4f61389ad1b50bd2e69",
    "uk_suffix.tsv": "6b65975be2d1fb607ae10e7a3b9476bfa6566e106245e4393cbfdc25751c6dca",
}


def run(cwd, tool, *args, every=False, tools=HERE, stdout=subprocess.DEVNULL):
    env = dict(os.environ, POLYG2P_SRC=SRC, POLYG2P_COUNT="all" if every else "")
    env.setdefault("CARGO_TARGET_DIR", os.path.join(ROOT, "target"))
    subprocess.run([sys.executable, os.path.join(tools, tool), *args], cwd=cwd, check=True, stdout=stdout, stderr=subprocess.DEVNULL, env=env)


def counts(d, a, every):
    """builds the tables in the folder d and gives their names"""
    go = lambda *x, **k: run(d, *x, every=every, **k)
    go("pt_open.py", "--out", "pt_open.tsv")
    go("ca_open.py", os.path.join(SRC, "cat_latn_central.tsv"), "ca_open.tsv")
    with open(os.path.join(d, "nl_eren.tsv"), "w", encoding="utf8") as f:
        go("nl_eren.py", stdout=f)
    names = ["pt_open.tsv", "ca_open.tsv", "nl_eren.tsv"]
    if a.petrocchi:
        go("it_stress.py")
        go("it_stress_table.py", os.path.abspath(a.petrocchi), "it_suffix.tsv")
        go("it_open.py")
        names += ["it_suffix.tsv", "it_open.tsv"]
    else:
        print("it_suffix.tsv, it_open.tsv: passed over, they need --petrocchi")
    if a.kaikki_uk and a.hrinchenko_uk:
        go("uk_kaikki.py", os.path.abspath(a.kaikki_uk), "kaikki_lex.tsv")
        go("uk_stress.py", "--kaikki", "kaikki_lex.tsv")
        with open(os.path.join(d, "uk_hrinchenko_forms.tsv"), "w", encoding="utf8") as f:
            go("uk_hrinchenko.py", "forms", os.path.abspath(a.hrinchenko_uk), stdout=f)
        names += ["uk_suffix.tsv", "uk_stem.tsv", "uk_hrinchenko_forms.tsv"]
    else:
        print("uk_suffix.tsv, uk_stem.tsv, uk_hrinchenko_forms.tsv: passed over, they need --kaikki-uk and --hrinchenko-uk")
    return names


def left(d, lang, every, tools=HERE):
    name = f"{lang.replace('-', '_')}_open_left.tsv"
    run(d, "open_left.py", lang, name, every=every, tools=tools)
    return name


def copy_source():
    """the source in target/held_out_src; files that are the same stay, so cargo builds only what changed"""
    files = subprocess.run(["git", "ls-files", "-co", "--exclude-standard", "--", ".", ":!bindings", ":!docs"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.split("\n")
    files = {f for f in files if f and os.path.isfile(os.path.join(ROOT, f))}
    for at, _, names in os.walk(TREE):
        for n in names:
            if os.path.relpath(os.path.join(at, n), TREE) not in files:
                os.remove(os.path.join(at, n))
    for f in files:
        put(os.path.join(ROOT, f), os.path.join(TREE, f))


def put(a, b):
    with open(a, "rb") as f:
        new = f.read()
    if os.path.exists(b):
        with open(b, "rb") as f:
            if f.read() == new:
                return
    os.makedirs(os.path.dirname(b), exist_ok=True)
    with open(b, "wb") as f:
        f.write(new)


def held_out(d, a):
    """the tables without the test words in d, and, with --left, in a copy of the source that has them all"""
    os.makedirs(d, exist_ok=True)
    with tempfile.TemporaryDirectory() as t:
        names = counts(t, a, False)
        for n in WORDS:
            with open(os.path.join(DATA, n), encoding="utf8") as x, open(os.path.join(t, n), "w", encoding="utf8") as y:
                y.writelines(l for l in x if l.startswith("#") or not is_test(l.split("\t")[0]))
            names.append(n)
        for n in names:
            put(os.path.join(t, n), os.path.join(d, n))
        if a.left:
            copy_source()
            for n in names:
                put(os.path.join(t, n), os.path.join(TREE, "data", n))
            for lang in LEFT:
                if lang != "it" or a.petrocchi:
                    n = left(t, lang, False, os.path.join(TREE, "tools"))
                    put(os.path.join(t, n), os.path.join(d, n))
                    put(os.path.join(t, n), os.path.join(TREE, "data", n))
                    names.append(n)
    return names


def inputs(p):
    p.add_argument("--petrocchi")
    p.add_argument("--kaikki-uk")
    p.add_argument("--hrinchenko-uk")


def main():
    p = argparse.ArgumentParser()
    g = p.add_mutually_exclusive_group(required=True)
    g.add_argument("--check", action="store_true")
    g.add_argument("--write", action="store_true")
    g.add_argument("--held-out", metavar="DIR")
    inputs(p)
    p.add_argument("--left", action="store_true")
    a = p.parse_args()
    if a.held_out:
        if os.path.realpath(a.held_out) == os.path.realpath(DATA):
            sys.exit("data/ holds the tables that ship, counted from all words: name another folder")
        print(*held_out(a.held_out, a), "without the test words in", a.held_out)
        return
    bad = 0

    def settle(name, path):
        nonlocal bad
        old = os.path.join(DATA, name)
        with open(path, encoding="utf8") as x, open(old, encoding="utf8") as y:
            same = x.read() == y.read()
        if a.write and not same:
            shutil.copyfile(path, old)
        bad += a.check and not same
        print(name, "as counted from all words" if same else "written" if a.write else "DIFFERS from the counts of all words")

    for name, sha in PUBLISHED.items():
        with open(os.path.join(DATA, name), "rb") as f:
            same = hashlib.sha256(f.read()).hexdigest() == sha
        bad += not same
        print(name, "is the file of version 0.3.0" if same else "IS NOT the file of version 0.3.0")
    with tempfile.TemporaryDirectory() as d:
        for name in counts(d, a, True):
            settle(name, os.path.join(d, name))
        for lang in LEFT if a.left else ():
            name = left(d, lang, True)
            settle(name, os.path.join(d, name))
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
