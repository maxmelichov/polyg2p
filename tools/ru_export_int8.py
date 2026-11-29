#!/usr/bin/env python3
"""Write the int8 ru-ctx.g2p (the copy compiled into the crate) from a train_ru.py checkpoint.

    python3 tools/ru_export_int8.py RUN/ru-ctx.pt RUN/vocab.json OUT.g2p [--d 384 --heads 8 --layers 8 --ff 1536]

train_ru.py --int8 does the same at save time; this is for a run that was continued with --init.
"""
import argparse
import json
import os
import sys

import torch

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import train_ru as T  # noqa: E402

ap = argparse.ArgumentParser()
ap.add_argument("pt")
ap.add_argument("vocab")
ap.add_argument("out")
ap.add_argument("--d", type=int, default=384)
ap.add_argument("--heads", type=int, default=8)
ap.add_argument("--layers", type=int, default=8)
ap.add_argument("--ff", type=int, default=1536)
ap.add_argument("--max-len", type=int, default=320)
a = ap.parse_args()
vocab = json.load(open(a.vocab, encoding="utf8"))
cfg = dict(d=a.d, heads=a.heads, layers=a.layers, ff=a.ff, max_len=a.max_len, n_vocab=len(vocab) + 2, n_cons=T.N_CONS, n_vow=T.N_VOW)
m = T.Student(cfg["n_vocab"], a.d, a.heads, a.layers, a.ff, a.max_len)
m.load_state_dict(torch.load(a.pt, map_location="cpu"))
print(T.export(m, vocab, a.out, cfg, int8=True), "bytes")
