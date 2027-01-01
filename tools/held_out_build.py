"""Builds the program that is scored on test words: the same source, the tables of counts without the test words. Prints the path of the program.

    G2P_CLI=$(uv run tools/held_out_build.py --petrocchi DIR --kaikki-uk FILE --hrinchenko-uk FILE --holoskevych-uk FILE) uv run tools/eval_rules.py it --split test ...

The program in target/release knows every word (data/counted_from.txt: all words), so the scorers refuse it for the languages of COUNTED in
tools/test_words.py. This one is built in a copy of the source, target/held_out_src, and says itself which languages it may be scored in: those whose
inputs were given (see tools/count_tables.py).
"""
# /// script
# requires-python = ">=3.10"
# dependencies = ["wordfreq"]
# ///
import argparse
import contextlib
import os
import subprocess
import sys
import tempfile

import count_tables as C
from test_words import COUNTED


def main():
    p = argparse.ArgumentParser()
    C.inputs(p)
    a = p.parse_args()
    a.left = True
    with contextlib.redirect_stdout(sys.stderr), tempfile.TemporaryDirectory() as d:
        C.held_out(d, a)
    need = {"it": a.petrocchi, "uk": a.kaikki_uk and a.hrinchenko_uk and a.holoskevych_uk}
    with open(os.path.join(C.TREE, "data", "counted_from.txt"), "w") as f:
        f.write("held out: " + " ".join(c for c in COUNTED if need.get(c, True)) + "\n")
    target = os.environ.get("CARGO_TARGET_DIR", os.path.join(C.ROOT, "target"))
    subprocess.run(["cargo", "build", "--config", 'profile.heldout.inherits="release"', "--profile", "heldout", "--bin", "g2p"], cwd=C.TREE, check=True, stdout=sys.stderr, env=dict(os.environ, CARGO_TARGET_DIR=target))
    print(os.path.join(os.path.abspath(target), "heldout", "g2p"))


if __name__ == "__main__":
    main()
