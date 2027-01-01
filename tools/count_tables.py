"""Builds the tables of data/ that hold counts over Wiktionary (WikiPron, kaikki.org) again, without the test words, or checks that they are so.

    uv run tools/count_tables.py --check [--petrocchi DIR] [--kaikki-uk kaikki.org-dictionary-Ukrainian.jsonl --hrinchenko-uk all.tsv] [--left]
    uv run tools/count_tables.py --write ...

POLYG2P_SRC is the folder with the WikiPron files (default: sources/). Test words: tools/test_words.py. The Italian tables need the text
of Petrocchi's dictionary (tools/it_petrocchi.py), the Ukrainian ones the extract of kaikki.org (320 MB) and the forms of Hrinchenko's dictionary
(tools/uk_hrinchenko.py build); they are passed over without these. The tables of --left are learned against what polyg2p says with the tables above them, so
they run cargo and come last. --check ends with status 1 when a table differs.
"""
# /// script
# requires-python = ">=3.10"
# dependencies = ["wordfreq"]
# ///
import argparse
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(HERE, "..", "data")
SRC = os.path.abspath(os.environ.get("POLYG2P_SRC", os.path.join(HERE, "..", "sources")))


def run(cwd, tool, *args, stdout=subprocess.DEVNULL):
    subprocess.run([sys.executable, os.path.join(HERE, tool), *args], cwd=cwd, check=True, stdout=stdout, stderr=subprocess.DEVNULL, env=dict(os.environ, POLYG2P_SRC=SRC))


def counts(d, petrocchi, kaikki, hrinchenko):
    """builds the tables in the folder d and gives their names"""
    run(d, "pt_open.py", "--out", "pt_open.tsv")
    run(d, "ca_open.py", os.path.join(SRC, "cat_latn_central.tsv"), "ca_open.tsv")
    with open(os.path.join(d, "nl_eren.tsv"), "w", encoding="utf8") as f:
        run(d, "nl_eren.py", stdout=f)
    names = ["pt_open.tsv", "ca_open.tsv", "nl_eren.tsv"]
    if petrocchi:
        run(d, "it_stress.py")
        run(d, "it_stress_table.py", os.path.abspath(petrocchi), "it_suffix.tsv")
        run(d, "it_open.py")
        names += ["it_suffix.tsv", "it_open.tsv"]
    if kaikki and hrinchenko:
        run(d, "uk_kaikki.py", os.path.abspath(kaikki), "kaikki_lex.tsv")
        run(d, "uk_stress.py", "--kaikki", "kaikki_lex.tsv", "--hrinchenko", os.path.abspath(hrinchenko))
        names += ["uk_suffix.tsv", "uk_stem.tsv"]
    return names


def main():
    a = argparse.ArgumentParser()
    g = a.add_mutually_exclusive_group(required=True)
    g.add_argument("--check", action="store_true")
    g.add_argument("--write", action="store_true")
    a.add_argument("--petrocchi")
    a.add_argument("--kaikki-uk")
    a.add_argument("--hrinchenko-uk")
    a.add_argument("--left", action="store_true")
    a = a.parse_args()
    bad = 0

    def settle(name, path):
        nonlocal bad
        old = os.path.join(DATA, name)
        with open(path, encoding="utf8") as x, open(old, encoding="utf8") as y:
            same = x.read() == y.read()
        if a.write and not same:
            shutil.copyfile(path, old)
        bad += a.check and not same
        print(name, "as built without the test words" if same else "written" if a.write else "DIFFERS from a build without the test words")

    with tempfile.TemporaryDirectory() as d:
        for name in counts(d, a.petrocchi, a.kaikki_uk, a.hrinchenko_uk):
            settle(name, os.path.join(d, name))
        if not a.petrocchi:
            print("it_suffix.tsv, it_open.tsv: passed over, they need --petrocchi")
        if not (a.kaikki_uk and a.hrinchenko_uk):
            print("uk_suffix.tsv, uk_stem.tsv: passed over, they need --kaikki-uk and --hrinchenko-uk")
        for lang in ("it", "pt", "pt-pt") if a.left else ():
            name = f"{lang.replace('-', '_')}_open_left.tsv"
            run(d, "open_left.py", lang, name)
            settle(name, os.path.join(d, name))
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
