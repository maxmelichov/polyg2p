#!/usr/bin/env python3
"""Score the Russian context model on sentences it was not trained on and that did not choose its checkpoint.

    ru_agreement.py select NEW.txt OUT.txt --seen SENTENCES.txt [--seen ...] [--max 3000]
    ru_agreement.py teacher OUT.txt TEACHER.tsv               (needs `pip install ruaccent onnxruntime`)
    ru_agreement.py score OUT.txt TEACHER.tsv --lex DATA_DIR
    ru_agreement.py yo NEW.txt --seen SENTENCES.txt --lex DATA_DIR

select   sentences of 4 to 40 words without digits and Latin letters that are no sentence of --seen when ё = е, case and
         punctuation are ignored. --seen lists all that may have been trained on (or a larger collection that holds it).
score    agreement with the teacher (RUAccent) on the words the model decides: which stress, е or ё. The teacher errs too
         (docs/heteronyms.md), so this says how well the copy follows it, not how often a reading is right.
yo       right or wrong by the writer: sentences that spell всё, чём, нём ... with ё are given without any ё; the words
         with е in sentences that have a ё elsewhere must stay as they are.
"""
from __future__ import annotations

import argparse
import collections
import os
import random
import re
import subprocess
import sys
import unicodedata
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ru_distill import fold  # noqa: E402

RU_CHECK = os.environ.get("RU_CHECK", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "release", "ru_check"))
WORD = re.compile(r"[А-Яа-яЁё]+")
VOWELS = "аеёиоуыэюя"
IPA_VOWELS = "aɐəɪʊiuoeɛɨɵɜʉæyɔ"
# spellings that ё divides, frequent enough to count one by one
YO = {"все": "всё", "чем": "чём", "нем": "нём", "берет": "берёт", "узнаем": "узнаём", "небо": "нёбо", "узнает": "узнаёт", "осел": "осёл"}


def lines(path):
    with open(path, encoding="utf8") as f:
        return [line.rstrip("\n") for line in f]


def clean(s):
    return unicodedata.normalize("NFC", s).replace("\u0301", "").replace("…", ".").strip()


def fresh(new, seen_files):
    seen = {fold(s) for f in seen_files for s in lines(f)}
    out = []
    for s in map(clean, lines(new)):
        k = fold(s)
        if k in seen or re.search(r"[A-Za-z0-9]", s) or len(s) > 260 or not 4 <= len(WORD.findall(s)) <= 40:
            continue
        seen.add(k)
        out.append(s)
    return out


def report(sentences, lex, model=True):
    """[(word, tier, ipa), ...] of every sentence."""
    env = dict(os.environ, POLYG2P_RU_CTX="1" if model else "0")
    def run(part):
        r = subprocess.run([RU_CHECK, "--report", "--lex", lex], input="".join(s + "\n" for s in part), capture_output=True, text=True, check=True, env=env)
        return [[tuple(x.split("\t")) for x in block.split("\n")[1:]] for block in r.stdout.split("\n\n")[: len(part)]]

    step = len(sentences) // 4 + 1
    with ThreadPoolExecutor(4) as pool:
        return [x for part in pool.map(run, [sentences[k:k + step] for k in range(0, len(sentences), step)]) for x in part]


def syllable(ipa):
    return sum(c in IPA_VOWELS for c in ipa.split("ˈ")[0]) if "ˈ" in ipa else None


def rate(name, ok, n):
    print(f"{name:46s} {ok}/{n} = {100 * ok / max(n, 1):.1f} %")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("do", choices=["select", "teacher", "score", "yo"])
    ap.add_argument("text")
    ap.add_argument("out", nargs="?")
    ap.add_argument("--seen", action="append", default=[])
    ap.add_argument("--lex")
    ap.add_argument("--max", type=int, default=0)
    a = ap.parse_args()
    if a.do == "select":
        rows = fresh(a.text, a.seen)
        random.Random(0).shuffle(rows)
        rows = rows[: a.max or None]
        with open(a.out, "w", encoding="utf8") as f:
            f.writelines(s + "\n" for s in rows)
        print(len(rows), "sentences")
    elif a.do == "teacher":
        from ruaccent import RUAccent
        acc = RUAccent()
        acc.load(omograph_model_size="turbo3.1", use_dictionary=True, tiny_mode=False, device="CPU")
        with open(a.out, "w", encoding="utf8") as f:
            for s in lines(a.text):
                f.write(s + "\t" + acc.process_all(s) + "\n")
    elif a.do == "score":
        teacher = [x.split("\t") for x in lines(a.out)]
        teacher = {s: re.findall(r"[А-Яа-яЁё+]+", t) for s, t in teacher}
        sentences = [s for s in lines(a.text) if s in teacher]
        n = collections.Counter()
        with_model, without = report(sentences, a.lex), report(sentences, a.lex, model=False)
        for s, m, w in zip(sentences, with_model, without):
            t = teacher[s]
            if len(t) != len(m) or any(fold(x.replace("+", "")) != fold(y[0]) for x, y in zip(t, m)):
                n["not aligned"] += 1
                continue
            same, asked = True, 0
            for want, (word, tier, ipa), (_, _, first) in zip(t, m, w):
                plain = want.replace("+", "").lower()
                if word in YO and "ё" not in word:
                    asked += 1
                    n["ё"] += 1
                    ok = (tier == "yo") == ("ё" in plain)
                    n["ё same"] += ok
                    same &= ok
                elif tier == "homograph-model" and "+" in want:
                    asked += 1
                    k = sum(c in VOWELS for c in want.lower().split("+")[0])
                    n["stress"] += 1
                    n["stress same"] += syllable(ipa) == k
                    n["first same"] += syllable(first) == k
                    same &= syllable(ipa) == k
            if asked:
                n["sentences"] += 1
                n["sentences same"] += same
        print(len(sentences), "sentences, not aligned:", n["not aligned"])
        rate("stress of a homograph as the teacher", n["stress same"], n["stress"])
        rate("  the dictionary's first candidate", n["first same"], n["stress"])
        rate("е / ё as the teacher", n["ё same"], n["ё"])
        rate("sentences with every decision the same", n["sentences same"], n["sentences"])
    else:
        rows = [s for s in fresh(a.text, a.seen) if "ё" in s.lower()]
        back = {v: k for k, v in YO.items()}
        rows = [s for s in rows if any(w in back or w in YO for w in map(str.lower, WORD.findall(s)))]
        n = collections.Counter()
        for s, m in zip(rows, report([s.replace("ё", "е").replace("Ё", "Е") for s in rows], a.lex)):
            for w, (_, tier, _) in zip(map(str.lower, WORD.findall(s)), m):
                if w in back:
                    n["ё"] += 1
                    n["ё right"] += tier == "yo"
                elif w in YO:
                    n["е"] += 1
                    n["е right"] += tier != "yo"
        print(len(rows), "sentences")
        rate("ё restored where the writer has it", n["ё right"], n["ё"])
        rate("е kept where the writer has it", n["е right"], n["е"])


if __name__ == "__main__":
    main()
