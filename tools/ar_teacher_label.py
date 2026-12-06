# /// script
# requires-python = ">=3.10"
# dependencies = ["torch", "transformers<5", "pandas", "numpy"]
# ///
"""Label undiacritized Levantine sentences with the Levanti diacritizer (guymorlan/levanti_arabic2diacritics,
CC BY-SA 4.0) as a teacher, in the row format of tools/ar_diac_data.py.

Input: the Levanti csv (rows without the diacritized column: Palestinian, Syrian, Lebanese, Jordanian,
Levantine; Egyptian is skipped). Rows whose text is a SHAMS sentence are dropped.

usage: uv run tools/ar_teacher_label.py sources/levanti/levanti_v1.csv build-data/ar_lev_teacher.jsonl [--limit N]
"""
from __future__ import annotations

import json
import sys
import time
import unicodedata

import pandas as pd
import torch
from transformers import AutoTokenizer, RobertaForTokenClassification

MARKS = {"ً", "ٌ", "ٍ", "َ", "ُ", "ِ", "ّ", "ْ", "ٰ", "ـ"}
CLASSES = ["a", "i", "u", "o"]  # teacher labels 1..4: fatha kasra damma sukun; 0 is shadda
DIALECT_TAG = {"Palestinian": "P", "Syrian": "S", "Lebanese": "L", "Jordanian": "J", "Levantine": "V"}


def clean(t: str) -> str:
    t = unicodedata.normalize("NFC", t)
    t = "".join(c for c in t if c not in MARKS and c not in "\u200f\u200e\u061c\u202a\u202b\u202c")
    return " ".join(t.split())


def main() -> None:
    src, dst = sys.argv[1], sys.argv[2]
    limit = int(sys.argv[sys.argv.index("--limit") + 1]) if "--limit" in sys.argv else None
    df = pd.read_csv(src, low_memory=False)
    df = df[df.diacritized.isna() & df.dialect.isin(DIALECT_TAG)]
    shams = {json.loads(l)["transcription"].strip() for l in open("sources/shams/shams_text.jsonl", encoding="utf-8")}
    texts = []
    for t, d in zip(df.arabic, df.dialect):
        t = clean(str(t))
        if 4 <= len(t) <= 300 and t not in shams:
            texts.append((t, DIALECT_TAG[d]))
    if limit:
        texts = texts[:limit]
    dev = "mps" if torch.backends.mps.is_available() else ("cuda" if torch.cuda.is_available() else "cpu")
    tok = AutoTokenizer.from_pretrained("guymorlan/levanti_arabic2diacritics")
    model = RobertaForTokenClassification.from_pretrained("guymorlan/levanti_arabic2diacritics").to(dev).eval()
    texts.sort(key=lambda x: len(x[0]))
    t0, done = time.time(), 0
    with open(dst, "w", encoding="utf-8") as f, torch.no_grad():
        bs = 64
        for k in range(0, len(texts), bs):
            batch = texts[k:k + bs]
            enc = tok([t for t, _ in batch], return_tensors="pt", padding=True)
            logits = model(**{n: v.to(dev) for n, v in enc.items()}).logits.sigmoid().cpu()
            for j, (t, d) in enumerate(batch):
                ids = enc["input_ids"][j]
                n = int(enc["attention_mask"][j].sum()) - 2
                if n != len(t):  # tokenizer did not map one token per character: skip
                    continue
                p = logits[j, 1:n + 1]
                v, s = [], []
                for c, row in zip(t, p):
                    if "ء" <= c <= "ي":
                        best = int(row[1:5].argmax())
                        v.append(CLASSES[best] if float(row[1 + best]) > 0.5 else "-")
                        s.append("1" if float(row[0]) > 0.5 else "0")
                    else:
                        v.append("-")
                        s.append("0")
                f.write(json.dumps({"t": t, "v": "".join(v), "s": "".join(s), "d": d}, ensure_ascii=False) + "\n")
                done += 1
            if (k // bs) % 200 == 0:
                print(f"{done}/{len(texts)} {done / (time.time() - t0):.0f} sent/s", flush=True)
    print(f"{done} rows -> {dst}")


if __name__ == "__main__":
    main()
