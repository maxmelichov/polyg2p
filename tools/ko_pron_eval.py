# /// script
# requires-python = ">=3.9"
# ///
"""Korean against dictionary pronunciations written in Hangul (국립국어원 한국어기초사전 / 표준국어대사전, CC BY-SA 2.0 KR,
evaluation only; or the examples of the Standard Pronunciation Rules).

GOLD is a TSV `text TAB pronunciation|pronunciation...`. The Hangul pronunciation is spelled out letter by letter (it
already holds every sound change) and both sides go through collapse_ko.py, plus: vowel length dropped, a written `의`
inside a word counts as `이` or `에` as the dictionaries allow, and ㅖ/ㅔ after a consonant are the same.

usage: ko_pron_eval.py GOLD [--cli g2p] [--show N]
"""
import argparse, collections, os, random, re, subprocess, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import collapse_ko

ON = "k k͈ n t t͈ ɾ m p p͈ s s͈ _ tɕ tɕ͈ tɕh kh th ph h".split()
VO = "a e ja je ʌ e jʌ je o wa we we jo u wʌ we wi ju ɯ ɯi i".split()
CO = ["", "k", "k", "k", "n", "n", "n", "t", "ɫ", "k", "m", "ɫ", "ɫ", "ɫ", "p", "ɫ", "m", "p", "p", "t", "t", "ŋ", "t", "t", "k", "t", "p", "t"]


def canon(ipa):
    s = collapse_ko.collapse(collapse_ko.collapse_raw(ipa))
    s = re.sub(r"(?<=[^aeouiʌɯ])je", "e", s)
    return s.replace("ɕ", "s").replace("ɯi", "i").replace("sj", "s")


def spell(h):
    out = []
    for c in h:
        n = ord(c) - 0xAC00
        if not 0 <= n < 11172:
            continue
        on, v, co = ON[n // 588], VO[n % 588 // 28], CO[n % 28]
        out.append(("" if on == "_" else on) + v + co)
    return canon("".join(out))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("gold")
    ap.add_argument("--cli", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "release", "g2p"))
    ap.add_argument("--data")
    ap.add_argument("--show", type=int, default=0)
    a = ap.parse_args()
    gold = [l.rstrip("\n").split("\t") for l in open(a.gold, encoding="utf8")]
    out = subprocess.run([a.cli, "ko"] + (["--data", a.data] if a.data else []), input="\n".join(g[0] for g in gold) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")
    ok, bad = 0, []
    for (w, p), o in zip(gold, out):
        q = canon(o)
        g = [spell(x) for x in p.split("|")]
        # 의: i or e; the written ㅅ of a compound may be kept as t (Rule 30: 냇가 내까 / 낻까)
        loose = [re.sub("t(?=ˀ)", "", x) for x in [q] + g]
        if q in g or loose[0] in loose[1:] or "의" in w and q.replace("e", "i") in [x.replace("e", "i") for x in g]:
            ok += 1
        else:
            bad.append((w, p, q, g[0]))
    print(f"{os.path.basename(a.gold)}: {len(gold)} items, {ok / len(gold):.2%} correct")
    random.seed(0)
    for b in random.sample(bad, min(a.show, len(bad))):
        print("  ", *b)


if __name__ == "__main__":
    main()
