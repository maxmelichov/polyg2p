# /// script
# requires-python = ">=3.9"
# ///
"""Japanese accent phrases against labels in the JSUT notation (`^ハ]シヲ#モ]ッテ$`; jsut-label, CC BY-SA 4.0, evaluation only).

GOLD is a TSV `text TAB label`. Only sentences whose mora sequence matches the label are scored. Prints: how many that is;
precision / recall / F1 of accent phrase boundaries (pauses count as boundaries on both sides); the share of phrases with the
right accent nucleus among those whose span matches; mora high/low accuracy; sentences right as a whole.

usage: ja_accent_eval.py GOLD --data DIR [--cli g2p]
"""
import argparse, os, re, subprocess

SMALL = "ァィゥェォャュョヮ"


def parse(s):
    """-> morae, boundary set, [(start, end, nucleus or 0)], H/L per mora"""
    morae, starts, falls, rises = [], [0], set(), set()
    for c in s:
        if c in "^$?":
            continue
        if c in "#_":
            starts.append(len(morae))
        elif c == "]":
            falls.add(len(morae))
        elif c == "[":
            rises.add(len(morae))
        elif c in SMALL and morae:
            morae[-1] += c
        else:
            morae.append(c)
    starts = sorted(set(starts))
    ends = starts[1:] + [len(morae)]
    ph, hl = [], []
    for a, b in zip(starts, ends):
        n = next((k - a for k in sorted(falls) if a < k < b), 0)
        ph.append((a, b, n))
        for i in range(b - a):
            hl.append(1 if (n == 1 and i == 0) or (n != 1 and i >= 1 and (n == 0 or i < n)) else 0)
    return morae, set(starts[1:]), ph, hl


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("gold")
    ap.add_argument("--data", required=True)
    ap.add_argument("--cli", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "release", "g2p"))
    a = ap.parse_args()
    gold = [l.rstrip("\n").split("\t") for l in open(a.gold, encoding="utf8")]
    out = subprocess.run([a.cli, "ja-kana", "--data", a.data], input="\n".join(g[0] for g in gold) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")
    n = tp = np_ = ng = span = spang = nuc = hl = hln = exact = 0
    for (_, lab), o in zip(gold, out):
        gm, gb, gp, gh = parse(lab)
        pm, pb, pp, ph = parse(o)
        if gm != pm:
            continue
        n += 1
        tp += len(gb & pb); np_ += len(pb); ng += len(gb)
        d = {(x, y): k for x, y, k in pp}
        for x, y, k in gp:
            spang += 1
            if (x, y) in d:
                span += 1
                nuc += d[x, y] == k
        hl += sum(x == y for x, y in zip(gh, ph)); hln += len(gh)
        exact += gb == pb and gp == pp
    p, r = tp / np_, tp / ng
    print(f"{os.path.basename(a.gold)}: {len(gold)} sentences, {n} with the label's morae")
    print(f"  boundaries P {p:.1%} R {r:.1%} F1 {2 * p * r / (p + r):.1%}   phrases matched {span / spang:.1%}, nucleus right {nuc / span:.1%}")
    print(f"  mora H/L {hl / hln:.1%}   sentence exact {exact / n:.1%}")


if __name__ == "__main__":
    main()
