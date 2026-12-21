# /// script
# requires-python = ">=3.10"
# ///
"""Diacritization error rate (DER) and word error rate (WER) of the Arabic tagger on a vowelled test file.

The gold file has one fully vowelled line per item (e.g. the Tashkeela test split of Fadel et al. 2019,
or WikiNews of Darwish et al. 2017). Each line is stripped of its marks, vowelled by
target/release/ar_diac (the same code path as the phonemizer), and compared letter by letter, as in
Fadel et al.'s scorer: every Arabic letter is one unit, its label is the set of marks after it
(vowel / tanwin / sukun, plus shadda).

  no-CE    the last letter of every word is not scored (case endings: the tagger reads pausal forms)
  CE       every letter is scored
A word is wrong when any of its scored letters is wrong.

usage: uv run tools/ar_der.py GOLD.txt --code ar --data DIR [--limit N] [--dump PRED.txt]
"""
from __future__ import annotations

import argparse
import os
import subprocess
import unicodedata

MARKS = set("ًٌٍَُِّْ")
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def is_letter(c: str) -> bool:
    return "ء" <= c <= "ي"


def units(line: str) -> list[tuple[str, str]]:
    """(letter, sorted marks) for every Arabic letter; other characters are word separators."""
    out: list[tuple[str, str]] = []
    line = unicodedata.normalize("NFC", line)
    for c in line:
        if c in MARKS:
            if out and out[-1][0] != " ":
                out[-1] = (out[-1][0], "".join(sorted(out[-1][1] + c)))
        elif is_letter(c):
            out.append((c, ""))
        elif c in "ٰـ":
            continue
        elif not out or out[-1][0] != " ":
            out.append((" ", ""))
    return out


def words(u: list[tuple[str, str]]) -> list[list[tuple[str, str]]]:
    w, cur = [], []
    for x in u:
        if x[0] == " ":
            if cur:
                w.append(cur)
            cur = []
        else:
            cur.append(x)
    if cur:
        w.append(cur)
    return w


def strip(line: str) -> str:
    return "".join(c for c in unicodedata.normalize("NFC", line) if c not in MARKS and c != "ٰ")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("gold")
    ap.add_argument("--code", default="ar")
    ap.add_argument("--data", required=True)
    ap.add_argument("--limit", type=int)
    ap.add_argument("--dump")
    ap.add_argument("--bin", default=os.path.join(ROOT, "target", "release", "ar_diac"), help="the ar_diac binary")
    a = ap.parse_args()
    gold = [l.rstrip("\n") for l in open(a.gold, encoding="utf-8") if l.strip()]
    if a.limit:
        gold = gold[: a.limit]
    inp = "".join(strip(g).replace("\n", " ") + "\n" for g in gold)
    exe = a.bin
    pred = subprocess.run([exe, a.code, a.data], input=inp, capture_output=True, text=True, check=True).stdout.splitlines()
    if a.dump:
        open(a.dump, "w", encoding="utf-8").write("\n".join(pred) + "\n")
    res = {k: [0, 0, 0, 0] for k in ("CE", "no-CE")}  # letter errors, letters, word errors, words
    skipped = 0
    for g, p in zip(gold, pred):
        gw, pw = words(units(g)), words(units(p))
        if [[c for c, _ in w] for w in gw] != [[c for c, _ in w] for w in pw]:
            skipped += 1
            continue
        for a_w, b_w in zip(gw, pw):
            for k in res:
                n = len(a_w) - (1 if k == "no-CE" else 0)
                errs = sum(1 for x, y in zip(a_w[:n], b_w[:n]) if x[1] != y[1])
                res[k][0] += errs
                res[k][1] += n
                if n > 0:
                    res[k][2] += errs > 0
                    res[k][3] += 1
    print(f"{os.path.basename(a.gold)} code {a.code}: {len(gold)} lines ({skipped} skipped: letters differ)")
    for k, (e, n, we, wn) in res.items():
        print(f"  {k:6s} DER {100 * e / max(1, n):6.2f}%  WER {100 * we / max(1, wn):6.2f}%  ({n} letters, {wn} words)")


if __name__ == "__main__":
    main()
