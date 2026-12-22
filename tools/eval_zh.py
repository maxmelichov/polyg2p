#!/usr/bin/env python3
"""Syllable accuracy of Mandarin or Cantonese on labelled sentences: polyg2p, and with --pypinyin pypinyin.

    uv run --with pypinyin tools/eval_zh.py FILE.tsv [--lang zh|zh-tw|yue] [--data DIR] [--lexical] [--pypinyin] [--show N]

FILE: `sentence<TAB>characters separated by spaces<TAB>pinyin or Jyutping separated by spaces` (neutral tone 5, erhua r5).
--lexical compares dictionary tones (labels without tone sandhi). Three scores for Mandarin: every tone, a neutral tone
taken as right for the full one (label sets differ on it), and second for third as well. Text that is not Chinese becomes
`X` first, so the labels stay aligned.
"""
import argparse
import collections
import os
import re
import subprocess

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HAN = "\u3400-\u9fff\uf900-\ufaff\U00020000-\U0003ffff〇"


def ours(lines, a):
    mode = {"zh": "zh-pinyin", "zh-tw": "zh-tw-pinyin", "yue": "yue-jyutping"}[a.lang]
    cmd = [os.environ.get("G2P_CLI", f"{ROOT}/target/release/g2p"), mode, "--data", a.data] + ["--lexical"] * a.lexical
    out = subprocess.run(cmd, input="\n".join(lines) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")
    return [[x for x in re.split(r"[ /]+", o) if x[-1:].isdigit()] for o in out[: len(lines)]]


def pypinyin(lines, a):
    from pypinyin import Style, lazy_pinyin

    opt = dict(style=Style.TONE3, neutral_tone_with_five=True, tone_sandhi=not a.lexical)
    return [[x if x[-1].isdigit() else "?" for r in re.findall(f"[{HAN}]+", l) for x in lazy_pinyin(r, **opt)] for l in lines]


def score(rows, preds, show):
    n = ok = neutral = third = sent = other = 0
    err = collections.Counter()
    for (h, g), p in zip(rows, preds):
        n += len(g)
        if len(p) != len(g):
            other += 1
            continue
        full = True
        for c, x, y in zip(h, g, p):
            y = "r5" if x == "r5" and y[:2] == "er" else y
            if x == y:
                ok += 1
                continue
            full = False
            err[c, x, y] += 1
            if x[:-1] == y[:-1]:
                neutral += "5" in (x[-1], y[-1])
                third += {x[-1], y[-1]} == {"2", "3"}
        sent += full
    r = lambda k: f"{100 * k / n:.2f}%"
    print(f"{n} syllables, {len(rows)} sentences: {r(ok)}; neutral tone tolerated {r(ok + neutral)}; third tone too {r(ok + neutral + third)}; whole sentences {100 * sent / len(rows):.1f}%; not aligned {other}")
    if show:
        print("  ", " ".join(f"{c}:{x}>{y}={k}" for (c, x, y), k in err.most_common(show)))


def main():
    p = argparse.ArgumentParser()
    p.add_argument("file")
    p.add_argument("--lang", default="zh")
    p.add_argument("--data", default=f"{ROOT}/bindings/python/python/polyg2p/data")
    p.add_argument("--lexical", action="store_true")
    p.add_argument("--pypinyin", action="store_true")
    p.add_argument("--show", type=int, default=0)
    a = p.parse_args()
    lines, rows = [], []
    for l in open(a.file, encoding="utf8"):
        s, h, g = l.rstrip("\n").split("\t")
        H, G = [], []
        for c, x in zip(h.split(" "), g.split(" ")):
            if len(c) == 2 and c[1] == "儿" and x[-2] == "r":  # 料儿 liaor4
                H += [c[0], "儿"]
                G += [x[:-2] + x[-1], "r5"]
            else:
                H.append(c)
                G.append(x)
        lines.append(re.sub(f"[^{HAN}，。！？、；：,.!?;:]+", "X", s))
        rows.append((H, G))
    print("polyg2p :", end=" ")
    score(rows, ours(lines, a), a.show)
    if a.pypinyin:
        print("pypinyin:", end=" ")
        score(rows, pypinyin(lines, a), a.show)


if __name__ == "__main__":
    main()
