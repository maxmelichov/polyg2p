"""Stress accuracy of the `g2p` command on text that carries stress marks (U+0301 after the stressed vowel).

usage: stress_eval.py LANG FILE [--data DIR] [--words] [--show N] [--top]

FILE has one marked sentence per line (default), or with --words one marked word per line (further columns are ignored).
The marks are removed, the text goes through the engine (G2P_CLI picks the binary) and the nucleus after the `ˈ` of
every token is compared with the marked vowel. Counted: words with two or more vowels and at least one mark. A word with
two marks (по́ми́лка) accepts either. A token without `ˈ` is wrong. Sentences whose token count changes (numbers,
abbreviations) are skipped and reported.
"""
import argparse, collections, os, re, subprocess, unicodedata

A = "́"
LETTERS = {"be": "аоуыэеёюяі", "uk": "аоуеиіїєюя", "ru": "аоуыэеёюяи", "sl": "aeiou"}
NUC = re.compile("(?:[aɑɐæɛeəɜɪiɨoɔɵuʊʉɯʌyø]̯?)")


def nuclei_before(ph):
    """index of the stressed nucleus in a phoneme string, None without a primary mark"""
    k = ph.find("ˈ")
    if k < 0:
        return None
    return sum(1 for m in NUC.finditer(ph[:k]) if not m.group().endswith("̯"))


def gold_marks(w, vowels):
    out, n = set(), -1
    for c in w:
        if c.lower() in vowels:
            n += 1
        elif c == A and n >= 0:
            out.add(n)
    return out, n + 1


def cli(lines, lang, data):
    exe = os.environ.get("G2P_CLI", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "release", "g2p"))
    cmd = [exe, lang] + (["--data", data] if data else [])
    return subprocess.run(cmd, input="\n".join(lines) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")[: len(lines)]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("lang"); ap.add_argument("file"); ap.add_argument("--data"); ap.add_argument("--words", action="store_true")
    ap.add_argument("--show", type=int, default=0)
    a = ap.parse_args()
    vs = LETTERS[a.lang]
    lines = [unicodedata.normalize("NFC", l.rstrip("\n").split("\t")[0]) if a.words else l.rstrip("\n") for l in open(a.file, encoding="utf8")]
    # й ї are single letters after NFC; the acute never composes with a Cyrillic vowel
    lines = [unicodedata.normalize("NFD", l).replace("й", "й").replace("ї", "ї").replace("ё", "ё").replace("ў", "ў") if a.lang != "sl" else l for l in lines]
    out = cli([l.replace(A, "") for l in lines], a.lang, a.data)
    n = ok = nomark = skipped = 0
    err = collections.Counter(); tot = collections.Counter()
    tok = re.compile(r"[\ẃ'’ʼ-]+")
    for l, o in zip(lines, out):
        gw = [w for w in tok.findall(l) if any(c.isalpha() for c in w)]
        ow = [w for w in o.split() if re.search(r"\w", w)]
        if a.words:
            gw, ow = [l], ["".join(ow)] if len(ow) != 1 else ow
        if len(gw) != len(ow):
            skipped += 1
            continue
        for g, p in zip(gw, ow):
            m, nv = gold_marks(g, vs)
            if nv < 2 or not m or "-" in g:
                continue
            k = nuclei_before(p)
            n += 1; tot[g.lower()] += 1
            if k is None:
                nomark += 1
            if k in m:
                ok += 1
            else:
                err[(g.lower(), p)] += 1
    print(f"[{a.lang}] {os.path.basename(a.file)}: stress right {100 * ok / max(n, 1):.2f}%  (n = {n}, without a mark {nomark}, lines skipped {skipped}/{len(lines)})")
    for (g, p), c in err.most_common(a.show):
        print(f"   {c:4d}  {g}  {p}")


if __name__ == "__main__":
    main()
