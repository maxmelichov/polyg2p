# /// script
# requires-python = ">=3.10"
# dependencies = ["jiwer>=3.0"]
# ///
"""Score Arabic G2P / diacritization on SHAMS (Levantine Arabic) with the official scorer code.

SHAMS is a test-only benchmark, so it is split here into dev (about 20%, look as often as
needed) and test (the rest, scored rarely; log every look in tests/locked/LOOKS.tsv). The split
is a hash of seg_id, so it never changes. The leaderboard scores all 1,300 rows.

usage:
  uv run tools/shams_score.py g2p PRED.jsonl [--split dev|test|all] [--show N]
  uv run tools/shams_score.py run [--split dev] [--from vocalized|plain] [--dialect auto|ar-lb|...] [--show N]
      runs target/release/g2p on the split and scores it (--from vocalized = gold diacritics in,
      which measures the rules alone)

Data: sources/shams/shams_text.jsonl (from the dataset parquet) and sources/shams/eval (a clone
of github.com/bensapirstein/shams, MIT).
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SHAMS = os.path.join(ROOT, "sources", "shams")
sys.path.insert(0, os.path.join(SHAMS, "eval"))

from shams_eval import metrics  # noqa: E402
from shams_eval.normalization import phonetic  # noqa: E402


DIALECT = {"Lebanese": "ar-lb", "Syrian": "ar-sy", "Jordanian": "ar-jo",
           "Palestinian/Urban": "ar-ps", "Palestinian/Rural": "ar-ps-rural"}

# polyg2p's espeak-style IPA -> the SHAMS (DIN 31635) alphabet; longest first
IPA_DIN = [("ɡ", "g"), ("dʒ", "ǧ"), ("ʤ", "ǧ"), ("tʃ", "č"), ("ʧ", "č"), ("sˤ", "ṣ"), ("dˤ", "ḍ"), ("tˤ", "ṭ"), ("ðˤ", "ẓ"), ("zˤ", "ẓ"),
           ("aː", "ā"), ("iː", "ī"), ("uː", "ū"), ("eː", "ē"), ("oː", "ō"),
           ("ʃ", "š"), ("ʒ", "ǧ"), ("θ", "ṯ"), ("ð", "ḏ"), ("ħ", "ḥ"), ("x", "ḫ"), ("ɣ", "ġ"),
           ("ʕ", "ʿ"), ("ʔ", "ʾ"), ("j", "y"), ("ˈ", ""), ("ˌ", "")]


def ipa_to_din(t: str) -> str:
    for a, b in IPA_DIN:
        t = t.replace(a, b)
    return t


def split_of(seg_id: str) -> str:
    return "dev" if int(hashlib.sha256(seg_id.encode()).hexdigest(), 16) % 5 == 0 else "test"


def rows(split: str) -> list[dict]:
    out = []
    with open(os.path.join(SHAMS, "shams_text.jsonl"), encoding="utf-8") as f:
        for line in f:
            r = json.loads(line)
            if split == "all" or split_of(r["seg_id"]) == split:
                out.append(r)
    return out


def score_g2p(gold: list[dict], pred: dict[str, str], show: int) -> None:
    for level in ("neutral", "strict"):
        tot, by = metrics.ErrorCounts(), {}
        worst = []
        for r in gold:
            ref = phonetic.normalize(r["translit"], level)
            # polyg2p passes punctuation through (pauses); it is not part of the reading
            hyp = phonetic.normalize(re.sub(r"[,.;:?!…]", " ", pred.get(r["seg_id"], "")), level)
            c = metrics.char_counts(ref, hyp) if hyp.strip() else metrics.ErrorCounts(deletions=len(ref.replace(" ", "")))
            tot = tot + c
            by[r["subdialect"]] = by.get(r["subdialect"], metrics.ErrorCounts()) + c
            worst.append((c.errors / max(1, c.reference_units), r, ref, hyp))
        print(f"{level:8s} CER {100 * tot.errors / tot.reference_units:5.2f}%  (n={len(gold)})  "
              + "  ".join(f"{k.split('/')[-1][:5]} {100 * v.errors / v.reference_units:4.1f}" for k, v in sorted(by.items())))
        if level == "neutral" and show:
            worst.sort(key=lambda x: -x[0])
            for e, r, ref, hyp in worst[:show]:
                print(f"\n{100 * e:5.1f}% {r['subdialect']}  {r['transcription']}\n   voc {r['vocalized_transcript']}\n   ref {ref}\n   hyp {hyp}")


def load_pred(path: str, field: str) -> dict[str, str]:
    out = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            r = json.loads(line)
            out[r["seg_id"]] = r.get(field) or r.get("pred_translit") or r.get("prediction") or ""
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("task", choices=["g2p", "run"])
    ap.add_argument("pred", nargs="?")
    ap.add_argument("--split", default="dev", choices=["dev", "test", "all"])
    ap.add_argument("--show", type=int, default=0)
    ap.add_argument("--from", dest="src", default="plain", choices=["plain", "vocalized"])
    ap.add_argument("--dialect", default="auto", help="polyg2p code, or auto = the row's variety")
    ap.add_argument("--dump", help="write the predictions as a submission-style jsonl")
    ap.add_argument("--input", help="run: read the input text per seg_id from this jsonl (e.g. another system's diacritics)")
    ap.add_argument("--data", default=os.path.join(ROOT, "data-out"))
    ap.add_argument("--bin", default=os.path.join(ROOT, "target", "release", "g2p"), help="the g2p binary")
    a = ap.parse_args()
    gold = rows(a.split)
    if a.task == "g2p":
        score_g2p(gold, load_pred(a.pred, "prediction_translit"), a.show)
    else:
        field = "vocalized_transcript" if a.src == "vocalized" else "transcription"
        if a.input:
            given = {}
            for line in open(a.input, encoding="utf-8"):
                r = json.loads(line)
                given[r["seg_id"]] = r.get("prediction_raw") or r.get("pred_diacritics") or r.get("prediction") or ""
            gold = [dict(r, _in=given.get(r["seg_id"], "")) for r in gold]
            field = "_in"
        exe = a.bin
        pred = {}
        for sub in sorted({r["subdialect"] for r in gold}):
            part = [r for r in gold if r["subdialect"] == sub]
            inp = "".join(r[field].replace("\n", " ").strip() + "\n" for r in part)
            code = a.dialect if a.dialect != "auto" else DIALECT[sub]
            out = subprocess.run([exe, code, "--data", a.data], input=inp, capture_output=True,
                                 text=True, check=True).stdout.splitlines()
            pred.update({r["seg_id"]: ipa_to_din(o) for r, o in zip(part, out)})
        if a.dump:
            with open(a.dump, "w", encoding="utf-8") as f:
                for r in gold:
                    f.write(json.dumps({"seg_id": r["seg_id"], "prediction_translit": pred[r["seg_id"]]}, ensure_ascii=False) + "\n")
        score_g2p(gold, pred, a.show)


if __name__ == "__main__":
    main()
