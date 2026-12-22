"""Score polyg2p on the pronunciation lists of the African languages, dev and test kept apart.

A list is a TSV of `word<TAB>IPA` (several rows per word = accepted variants). The word decides the split:
int(sha256(NFC word), 16) % 5 == 0 is test, the rest is dev. Test is read once, at the end of a work line.

  africa_eval.py LANG LIST.tsv [--split dev|test] [--show N] [--cli PATH] [--old PATH] [--tone] [--length]
  africa_eval.py --nchlt DICT OUT.tsv       turn an NCHLT-inlang dictionary (X-SAMPA) into such a list

--old prints the words gained and lost against another binary. What is folded is listed in FOLD and, per
language, in LANG_FOLD: only notation (stress marks, ejective / breathy marks that no spelling contrasts,
tie bars) and what the spelling does not write (tone, vowel length) unless --tone / --length asks for it.
"""
import argparse, collections, hashlib, os, re, subprocess, sys, unicodedata

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SAMPA = {
    "E": "ɛ", "O": "ɔ", "N": "ŋ", "J": "ɲ", "J_h": "ɲʱ", "J\\": "ɟ", "K": "ɬ", "K\\": "ɮ", "S": "ʃ", "Z": "ʒ", "B": "β", "p\\": "ɸ",
    "G": "ɣ", "h\\": "ɦ", "g": "ɡ", "b_<": "ɓ", "b_h": "bʱ", "p_>": "pʼ", "t_>": "tʼ", "k_>": "kʼ", "c_>": "cʼ", "c_h": "cʰ",
    "p_h": "pʰ", "t_h": "tʰ", "k_h": "kʰ", "ts_>": "tsʼ", "ts_h": "tsʰ", "tS_>": "tʃʼ", "tS_h": "tʃʰ", "tK_>": "tɬʼ", "tK_h": "tɬʰ",
    "tl_>": "tɬʼ", "tl_h": "tɬʰ", "kK_>": "kɬʼ", "kx_>": "kxʼ", "d_0Z": "dʒ", "dZh": "dʒʱ", "dK": "dɮ", "dK\\": "dɮʱ", "dB": "dβ",
    "tp\\": "tɸ", "p\\s": "ɸs", "p\\S": "ɸʃ", "BZ": "βʒ", "fS": "fʃ", "ps_>": "psʼ", "ps_h": "psʰ", "pS_>": "pʃʼ", "pS_h": "pʃʰ",
    "l`": "ɭ", "s`": "ʂ", "n'": "ɳ", "dz`": "dʐ", "dz`h\\": "dʐʱ", "dh\\": "dʱ", "gh\\": "ɡʱ", "rh\\": "rʱ", "n_h": "nʱ", "m_h": "mʱ",
    "m_j": "ɱ", "pj_>": "pjʼ", "pj_h": "pjʰ", "tj_h": "tjʰ", "|\\": "ǀ", "|\\h": "ǀʰ", "|\\g_0": "ɡǀ", "!\\": "ǃ", "!\\h": "ǃʰ", "!\\g_0": "ɡǃ",
    "|\\|\\": "ǁ", "|\\|\\h": "ǁʰ", "|\\|\\g_0": "ɡǁ",
}
FOLD = [("͡", ""), ("ʧ", "tʃ"), ("ʤ", "dʒ"), ("ʦ", "ts"), ("ʣ", "dz"), ("g", "ɡ"), ("ˈ", ""), ("ˌ", ""), (".", ""), ("‿", ""), (" ", ""), ("/", ""), ("[", ""), ("]", ""),
        ("(", ""), (")", ""), ("|", ""),
        ("ᵐ", "m"), ("ⁿ", "n"), ("ᵑ", "ŋ"), ("ᶮ", "ɲ"), ("ᶬ", "m"), ("ɱ", "m"), ("ʼ", ""), ("ˀ", "")]
_E = [("ɛ", "e"), ("ɔ", "o")]
# the nasal before a stop, affricate or click takes its place, and a fricative after a nasal starts with a stop
# ([ndz mpf]): transcribers write it or not
_N = [("ŋk", "nk"), ("ŋɡ", "nɡ"), ("ŋǀ", "nǀ"), ("ŋǃ", "nǃ"), ("ŋǁ", "nǁ"), ("ɲtʃ", "ntʃ"), ("ɲdʒ", "ndʒ"), ("ɲc", "nc"), ("ɲɟ", "nɟ"),
      ("ndz", "nz"), ("nts", "ns"), ("mpf", "mf"), ("mbv", "mv")]
LANG_FOLD = {
    "zu": _E + [("ʱ", ""), ("ɠ", "k"), ("ɦ", "h"), ("kɬ", "kx")] + _N,
    "xh": _E + [("ʱ", ""), ("ɦ", "h"), ("mɓ", "mb"), ("nɡǀ", "nǀ"), ("nɡǃ", "nǃ"), ("nɡǁ", "nǁ"), ("ŋɡǀ", "nǀ"), ("ŋɡǃ", "nǃ"), ("ŋɡǁ", "nǁ"), ("ndɮ", "nɮ")] + _N,
    "om": _E + [("ɐ", "a"), ("ɑ", "a"), ("ɪ", "i"), ("ɨ", "i"), ("ʊ", "u"), ("ᶑ", "ɗ")],
}


def nfc(s):
    return unicodedata.normalize("NFC", s)


def is_test(w):
    return int(hashlib.sha256(nfc(w).encode()).hexdigest(), 16) % 5 == 0


def canon(s, lang, tone=False, length=False):
    s = unicodedata.normalize("NFD", s.strip())
    keep = set("̧̃" + ("̀́̂̌̄" if tone else ""))
    s = "".join(c for c in s if not unicodedata.combining(c) or c in keep)
    if not length:
        s = s.replace("ː", "").replace("ˑ", "")
    for a, b in FOLD + LANG_FOLD.get(lang, []):
        s = s.replace(a, b)
    return s


def edit(a, b):
    prev = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        cur = [i]
        for j, y in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[-1] + 1, prev[j - 1] + (x != y)))
        prev = cur
    return prev[-1]


def run(cli, lang, words, data):
    cmd = [cli, lang] + (["--data", data] if data else [])
    out = subprocess.run(cmd, input="\n".join(words) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")
    return dict(zip(words, out))


def nchlt(src, dst):
    with open(dst, "w", encoding="utf8") as o:
        for line in open(src, encoding="utf8"):
            w, p = line.rstrip("\n").split("\t")[:2]
            o.write(nfc(w) + "\t" + " ".join(SAMPA.get(x, x) for x in p.split()) + "\n")


def main():
    if sys.argv[1:2] == ["--nchlt"]:
        return nchlt(*sys.argv[2:4])
    ap = argparse.ArgumentParser()
    ap.add_argument("lang")
    ap.add_argument("list")
    ap.add_argument("--split", default="dev", choices=["dev", "test"])
    ap.add_argument("--show", type=int, default=0)
    ap.add_argument("--cli", default=os.path.join(ROOT, "target", "release", "g2p"))
    ap.add_argument("--old", default=None)
    ap.add_argument("--data", default=None)
    ap.add_argument("--tone", action="store_true")
    ap.add_argument("--length", action="store_true")
    ap.add_argument("--diff", action="store_true", help="count the commonest edits instead of listing words")
    a = ap.parse_args()
    gold = collections.defaultdict(set)
    for line in open(a.list, encoding="utf8"):
        f = line.rstrip("\n").split("\t")
        if len(f) >= 2 and f[0] and f[1]:
            gold[nfc(f[0])].add(canon(f[1], a.lang, a.tone, a.length))
    words = sorted(w for w in gold if is_test(w) == (a.split == "test"))

    def score(cli):
        pred = {w: canon(p, a.lang, a.tone, a.length) for w, p in run(cli, a.lang, words, a.data).items()}
        ok = {w for w in words if pred[w] in gold[w]}
        err = tot = 0
        for w in words:
            best = min(gold[w], key=lambda g: edit(pred[w], g))
            err += edit(pred[w], best)
            tot += len(best)
        print(f"{a.lang} {os.path.basename(a.list)} {a.split} n={len(words)} word acc {100*len(ok)/len(words):.2f}% PER {100*err/tot:.2f}%  [{cli}]")
        return pred, ok

    old = score(a.old) if a.old else None
    pred, ok = score(a.cli)
    if old:
        g, l = sorted(ok - old[1]), sorted(old[1] - ok)
        print(f"gained {len(g)}: {' '.join(g[:20])}\nlost {len(l)}: {' '.join(l[:40])}")
    bad = [w for w in words if w not in ok]
    if a.diff:
        import difflib
        c, ex = collections.Counter(), collections.defaultdict(list)
        for w in bad:
            g = min(gold[w], key=lambda g: edit(pred[w], g))
            for op, i, j, k, m in difflib.SequenceMatcher(None, pred[w], g, False).get_opcodes():
                if op != "equal":
                    key = (pred[w][i:j], g[k:m])
                    c[key] += 1
                    ex[key].append(w)
        for k, n in c.most_common(a.show or 30):
            print(f"{n:6d}  ours {k[0] or '-':8s} gold {k[1] or '-':8s} {' '.join(ex[k][:6])}")
    else:
        step = max(1, len(bad) // a.show) if a.show else 1
        for w in bad[::step][: a.show]:
            print(f"  {w}\t{pred[w]}\t{' | '.join(sorted(gold[w]))}")


if __name__ == "__main__":
    main()
