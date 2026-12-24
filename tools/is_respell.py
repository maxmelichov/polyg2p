"""The respelled words of data/rules/is.rules, from the Icelandic Pronunciation Dictionary (Grammatek / SÍM, CC BY 4.0).

For each dictionary word the rules misread (vowel length left aside) it looks for one or two changes of the spelling that give the
reading of the dictionary: a boundary between the members (·) or a sign of the rule file (κ τ φ aspirated, λ long l, ł tl, ʟ ν l and n
without a t before them, ϕ f, k and v for g and f). Words of the held-out fifth (tools/eval_rules.py) are left out.

usage: python3 tools/is_dict.py iceprondict is_dict.tsv; python3 tools/is_respell.py is_dict.tsv        (rewrites the list)
env: G2P_CLI (binary)
"""
import collections, hashlib, os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from collapse_is import collapse
from eval_rules import CLI, broad, edit_ops, phones

RULES = os.path.join(os.path.dirname(HERE), "data", "rules", "is.rules")
SIGNS = [("p", "φ"), ("t", "τ"), ("k", "κ"), ("ll", "λ"), ("ll", "ł"), ("g", "k"), ("f", "ϕ"), ("f", "v"), ("n", "ν"), ("l", "ʟ")]
lang = lambda s: broad(collapse(broad(s)))
short = lambda s: lang(s).replace("ː", "")


def changes(w):
    out = [w[:i] + "·" + w[i:] for i in range(2, len(w) - 1)]
    for a, b in SIGNS:
        out += [w[:m.start()] + b + w[m.end():] for m in re.finditer(a, w) if m.start() and w[m.start() - 1:m.end()] != "ng"]
    return out


def main():
    gold, words = collections.defaultdict(set), set()
    for line in open(sys.argv[1], encoding="utf8"):
        w, p = line.rstrip("\n").split("\t")
        words.add(w)
        if len(w) > 2 and not re.search(r"[\s\d-]", w) and int(hashlib.sha256(w.encode()).hexdigest(), 16) % 5:
            gold[w].add(p)
    text = open(RULES, encoding="utf8").read()
    head, rest = re.split(r"(?<=// begin of respelled words\n)(?:.*\n)*?(?=// end of respelled words)", text, maxsplit=1)
    with tempfile.TemporaryDirectory() as tmp:
        with open(os.path.join(tmp, "is.rules"), "w", encoding="utf8") as f:
            f.write(head + rest)

        def read(ws):
            env = dict(os.environ, POLYG2P_RULES=tmp)
            return subprocess.run([CLI, "is", "--words"], input="\n".join(ws) + "\n", capture_output=True, text=True, env=env, check=True).stdout.split("\n")

        def distance(p, w):  # in full notation; the dictionary leaves consonant length out
            f = lambda s: phones(re.sub(r"([^aɛɪiɔʏœuy])ː", r"\1", broad(s)))
            return min(edit_ops(f(p), f(x))[0] for x in gold[w])

        def kind(x):  # 0 a boundary before a word of the dictionary, 1 signs only, 2 another boundary; None: not used
            m = x.split("·")
            if len(m) == 1:
                return 1
            if min(map(len, m)) < 2 or len(m[-1]) < 3:
                return None
            if len(m) == 2 and m[1] in words and len(m[0]) > 2:
                return 0
            return None if any(q[0] in "aeiouyö" for q in m[1:]) else 2

        ws = sorted(gold)
        bad = [w for w, p in zip(ws, read(ws)) if short(p) not in {short(x) for x in gold[w]}]
        best, tries = {}, {w: changes(w) for w in bad}
        for cost in (1, 2):
            flat = [(w, x) for w, l in tries.items() for x in l]
            for (w, x), p in zip(flat, read([x for _, x in flat])):
                k = kind(x)
                # a last f is written f by the dictionary, v by the rules: no difference of the word
                if k is None or x.endswith("ϕ") or lang(p) not in {lang(y) for y in gold[w]}:
                    continue
                t = (k, distance(p, w), cost, x)
                if (k < 2 or t[1] < 2) and (w not in best or t < best[w]):
                    best[w] = t
            tries = {w: sorted({y for x in l for y in changes(x)}) for w, l in tries.items() if w not in best}
    with open(RULES, "w", encoding="utf8") as f:
        f.write(head + "".join(f"{w} = {best[w][3]}\n" for w in sorted(best)) + rest)
    print(len(ws), "words,", len(bad), "misread,", len(best), "respelled")


if __name__ == "__main__":
    main()
