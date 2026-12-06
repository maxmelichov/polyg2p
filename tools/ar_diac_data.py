# /// script
# requires-python = ">=3.10"
# dependencies = ["pandas", "pyarrow"]
# ///
"""Training rows for the Arabic diacritization tagger (tools/train_ar.py).

Source: the diacritized subset of Levanti (guymorlan/levanti, CC BY-SA 4.0): 113k Palestinian
sentences. Each row becomes the undiacritized text and two labels per character:
  v  vowel mark after the letter: - none, a fatha, i kasra, u damma, F fathatan, K kasratan,
     D dammatan, o sukun ("o" on ي/و after kasra/damma is the ē/ō of the dialect)
  s  shadda: 1 or 0
  d  variety tag: P (the Levanti diacritized subset is Palestinian), M for MSA
Non-letters get "-" and "0". Rows whose text is exactly a SHAMS sentence are dropped.
--pausal (MSA): drop the case vowel on the last letter of every word, as the dialects and
pausal reading do (fathatan stays: -an adverbs keep it).

MSA rows come from Abdou/arabic-tashkeel-dataset (labelled MIT, but its sources include Tashkeela, GPLv2, and
Wikipedia, CC BY-SA, so a model trained on it stays out of the wheel): pass its
parquet shards instead of the Levanti csv. Long passages are cut into sentences of at most 300
characters, and lines with few marks are dropped.

usage: uv run tools/ar_diac_data.py sources/levanti/levanti_v1.csv build-data/ar_lev.jsonl
       uv run tools/ar_diac_data.py sources/tashkeel/train-0000*.parquet build-data/ar_msa.jsonl [--max N]
"""
from __future__ import annotations

import json
import random
import sys
import unicodedata

import pandas as pd

MARK = {"َ": "a", "ِ": "i", "ُ": "u", "ً": "F", "ٍ": "K", "ٌ": "D", "ْ": "o"}
SHADDA = "ّ"
DROP = {"ٰ", "ـ", "\u200f", "\u200e", "\u061c"}


def is_mark(c: str) -> bool:
    return c in MARK or c == SHADDA


def row(diac: str) -> dict | None:
    diac = unicodedata.normalize("NFC", diac).strip()
    t, v, s = [], [], []
    for c in diac:
        if c in DROP:
            continue
        if is_mark(c):
            if not t:
                return None
            if c == SHADDA:
                s[-1] = "1"
            elif v[-1] == "-":
                v[-1] = MARK[c]
            continue
        t.append(c)
        v.append("-")
        s.append("0")
    if not t:
        return None
    return {"t": "".join(t), "v": "".join(v), "s": "".join(s)}


def sentences(text: str, limit: int = 300):
    """Cut a passage at sentence punctuation into pieces of at most `limit` characters."""
    import re
    for part in re.split(r"(?<=[.!?؟؛:\n])\s+", text):
        part = part.strip()
        while len(part) > limit:
            cut = part.rfind(" ", 0, limit)
            if cut <= 0:
                break
            yield part[:cut]
            part = part[cut + 1:]
        if part:
            yield part


def pausal(r: dict) -> dict:
    t, v = r["t"], list(r["v"])
    for k, c in enumerate(t):
        if "\u0621" <= c <= "\u064a" and (k + 1 == len(t) or not ("\u0621" <= t[k + 1] <= "\u064a")) and v[k] in "aiuKD":
            v[k] = "-"
    r["v"] = "".join(v)
    return r


def shams_texts() -> set[str]:
    """SHAMS sentences (test-only benchmark), undiacritized, to keep out of the training rows (exact match)."""
    out = set()
    try:
        for line in open("sources/shams/shams_text.jsonl", encoding="utf-8"):
            out.add(json.loads(line)["transcription"].strip())
    except FileNotFoundError:
        pass
    return out


def msa(paths: list[str], dst: str, max_rows: int, make_pausal: bool = False) -> None:
    shams = shams_texts()
    rows = []
    for path in paths:
        df = pd.read_parquet(path, columns=["vocalized", "source"])
        for v in df.vocalized:
            for sent in sentences(str(v)):
                r = row(sent)
                if not r or len(r["t"]) < 12 or r["t"].strip() in shams:
                    continue
                letters = sum(1 for c in r["t"] if "\u0621" <= c <= "\u064a")
                marked = sum(1 for c, m in zip(r["t"], r["v"]) if "\u0621" <= c <= "\u064a" and m != "-")
                if letters and marked / letters >= 0.6:
                    r["d"] = "M"
                    rows.append(pausal(r) if make_pausal else r)
            if len(rows) >= max_rows:
                # leaves this shard only: each later shard still adds one passage before this check stops it.
                # Kept as is so the rows match the trained models; they are shuffled and cut to max_rows.
                break
    random.seed(0)
    random.shuffle(rows)
    with open(dst, "w", encoding="utf-8") as f:
        for r in rows[:max_rows]:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    print(f"{min(len(rows), max_rows)} rows -> {dst}")


def main() -> None:
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    max_rows = int(sys.argv[sys.argv.index("--max") + 1]) if "--max" in sys.argv else 400_000
    if "--max" in sys.argv:
        args.remove(str(max_rows))
    if args[0].endswith(".parquet"):
        msa(args[:-1], args[-1], max_rows, "--pausal" in sys.argv)
        return
    src, dst = args[0], args[1]
    df = pd.read_csv(src, low_memory=False)
    df = df[df.diacritized.notna()]
    shams = shams_texts()
    rows = []
    for d in df.diacritized:
        r = row(str(d))
        if r and r["t"].strip() not in shams:
            r["d"] = "P"
            rows.append(r)
    random.seed(0)
    random.shuffle(rows)
    with open(dst, "w", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    print(f"{len(rows)} rows -> {dst}")


if __name__ == "__main__":
    main()
