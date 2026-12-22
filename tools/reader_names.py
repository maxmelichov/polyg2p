# /// script
# requires-python = ">=3.10"
# ///
"""Give the classes of a reading model (tools/train_reader.py) the strings they write (src/reader.rs): the tables WRITE_C and
WRITE_V of the language's aligner.   usage: uv run tools/reader_names.py fa_align IN.g2p OUT.g2p"""
import importlib
import json
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
m = importlib.import_module(sys.argv[1])
b = open(sys.argv[2], "rb").read()
n = struct.unpack("<I", b[4:8])[0]
h = json.loads(b[8:8 + n])
h["cons_vocab"] = [m.WRITE_C[c] for c in h["cons_vocab"]]
h["vow_vocab"] = [m.WRITE_V[c] for c in h["vow_vocab"]]
j = json.dumps(h, ensure_ascii=False).encode()
open(sys.argv[3], "wb").write(b"G2PT" + struct.pack("<I", len(j)) + j + b[8 + n:])
