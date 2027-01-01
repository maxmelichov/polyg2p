# /// script
# requires-python = ">=3.10"
# dependencies = ["phonemizer", "espeakng-loader"]
# ///
"""Score a rule-file language (data/rules/<code>.rules) against its gold word lists.

The gold (WikiPron files named in the header, `gold = eus_latn_broad ...`, or --gold FILE) is split by
sha256(word) % 5: bucket 0 is the test split, the rest is dev. Work on dev; `--split test` is for the final number,
prints no errors and appends a row to tests/locked/LOOKS.tsv.

Two scores, so that a generous fold cannot hide anything:
  broad   only notation is folded: tie bars, stress, syllable dots, fine diacritics, non-syllabic marks
  lang    also the pairs of tools/collapse_<code>.py (`PAIRS = [(from, to), ...]` or `def collapse(s)`), for
          differences between transcribers that the spelling cannot decide; every pair needs a reason there; its
          `def collapse_marks(s)` sees the string with the marks that the broad fold drops (`collapse_raw`, which some
          of these files have, belongs to tools/eval_acc.py and is not called here)
With --stress the position of the primary stress is scored on the words whose gold marks it.

usage: uv run tools/eval_rules.py CODE [--gold FILE...] [--show 40] [--pairs 25] [--espeak VOICE] [--stress]
                                       [--split dev|test] [--find REGEX]
env: G2P_CLI (binary), POLYG2P_SRC (gold folder), POLYG2P_RULES (rule folder, default data/rules of this checkout)
"""
import argparse, collections, datetime, hashlib, importlib, os, re, subprocess, sys, unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from test_words import left_out, need_held_out

ROOT = os.path.dirname(HERE)
SRC = os.environ.get("POLYG2P_SRC", os.path.join(ROOT, "sources"))
CLI = os.environ.get("G2P_CLI", os.path.join(ROOT, "target", "release", "g2p"))
RULES = os.environ.get("POLYG2P_RULES", os.path.join(ROOT, "data", "rules"))
LIG = {"ʦ": "ts", "ʣ": "dz", "ʧ": "tʃ", "ʤ": "dʒ", "ʨ": "tɕ", "ʥ": "dʑ", "g": "ɡ", "ɫ": "ɫ", "ᵻ": "ɪ",
       # prenasalised consonants: a raised nasal or a full one
       "ᵐ": "m", "ⁿ": "n", "ᵑ": "ŋ", "ᶮ": "ɲ", "ᶯ": "ɳ", "ᶬ": "ɱ"}
DROP = set("͜͡.‿ ˈˌ¹²()[]/|ˑ̯̝̞̟̠̪̹̜̘̙̽̆̚˕˖̈̊̍")  # ties, stress and pitch accents (¹ ²), brackets, fine diacritics


# set when the rule file writes tone letters: the gold's tone marks (á ā à ǎ â) become the same letters, after the vowel
TONE_LETTERS = False
TONE = {"\u0301": "˥", "\u0304": "˧", "\u0300": "˩", "\u030c": "˩˥", "\u0302": "˥˩", "\u030b": "˥˥", "\u030f": "˩˩", "\u1dc4": "˧˥", "\u1dc5": "˩˧"}


def tone_letters(s):
    out, tone = "", ""
    for c in s:
        if c in TONE:
            tone += TONE[c]
            continue
        if tone and not (unicodedata.combining(c) or c in "ːˑ"):
            out, tone = out + tone, ""
        out += c
    return out + tone


def broad(s):
    s = unicodedata.normalize("NFD", s)
    if TONE_LETTERS:
        s = tone_letters(s)
    return "".join(LIG.get(c, c) for c in s if c not in DROP)


def edit_ops(a, b):
    """Levenshtein distance and its operations (ours, gold)."""
    n, m = len(a), len(b)
    d = [[0] * (m + 1) for _ in range(n + 1)]
    for i in range(n + 1):
        d[i][0] = i
    for j in range(m + 1):
        d[0][j] = j
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            d[i][j] = min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + (a[i - 1] != b[j - 1]))
    ops, i, j = [], n, m
    while i or j:
        if i and j and d[i][j] == d[i - 1][j - 1] + (a[i - 1] != b[j - 1]):
            if a[i - 1] != b[j - 1]:
                ops.append((a[i - 1], b[j - 1]))
            i, j = i - 1, j - 1
        elif i and d[i][j] == d[i - 1][j] + 1:
            ops.append((a[i - 1], "-"))
            i -= 1
        else:
            ops.append(("-", b[j - 1]))
            j -= 1
    return d[n][m], ops


def phones(s):
    """Letters with their marks, so an error is counted once per phone."""
    out = []
    for c in s:
        if out and (unicodedata.combining(c) or c in "ʰʲʷˠˤʼːˀˁʱ"):  # (a tone letter is a phone of its own)
            out[-1] += c
        else:
            out.append(c)
    return out


def stress_at(s):
    """Index of the vowel after the primary stress mark, counted in vowels; None without a mark."""
    s = unicodedata.normalize("NFD", s)
    if "ˈ" not in s:
        return None
    isv = lambda i: s[i] in "aeiouyɑɐɒæɘəɚɛɜɝɞɤɨɪɔøœɶɵʉʊʌɯʏ" and s[i + 1:i + 2] != "̯" or s[i] == "̩"
    return sum(isv(i) for i in range(s.index("ˈ")))


def run(cmd, words, env=None):
    p = subprocess.run(cmd, input="\n".join(words) + "\n", capture_output=True, text=True, env=env)
    if p.returncode:
        sys.exit(p.stderr)
    return p.stdout.split("\n")[: len(words)]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("code")
    ap.add_argument("--gold", nargs="*")
    ap.add_argument("--split", choices=["dev", "test"], default="dev")
    ap.add_argument("--show", type=int, default=0)
    ap.add_argument("--pairs", type=int, default=0)
    ap.add_argument("--find", help="show dev errors whose word matches this regular expression")
    ap.add_argument("--espeak", help="espeak-ng voice to compare with")
    ap.add_argument("--stress", action="store_true")
    ap.add_argument("--blind", metavar="RE", help="one more row in which what matches RE counts on neither side, e.g. ː for a spelling without vowel length")
    ap.add_argument("--again", action="store_true", help="score test words that already have a row in tests/locked/LOOKS.tsv")
    a = ap.parse_args()
    if a.split == "test":
        need_held_out(CLI, a.code)
    rf = os.path.join(RULES, a.code + ".rules")
    head = open(rf, encoding="utf8").read() if os.path.exists(rf) else ""
    global TONE_LETTERS
    TONE_LETTERS = bool(re.search("[˥˦˧˨˩]", head))
    named = (re.search(r"^gold\s*=\s*(.+)$", head, re.M) or [None, ""])[1].split("//")
    files = a.gold or named[0].split()
    if not files:
        sys.exit("no gold: add `gold = xxx_latn_broad` to the header or pass --gold FILE")
    gold = collections.defaultdict(set)
    for f in files:
        f = f if os.path.exists(f) else os.path.join(SRC, f + ("" if f.endswith(".tsv") else ".tsv"))
        if not os.path.exists(f):
            sys.exit(f"no gold file {f}" + "".join(f": {n.strip()}" for n in named[1:]))
        for line in open(f, encoding="utf8"):
            c = line.rstrip("\n").split("\t")
            w = unicodedata.normalize("NFC", c[0]).strip()
            if len(c) > 1 and w and not re.search(r"[\s\d]", w) and not w.startswith("-") and not w.endswith("-"):
                gold[w].add(c[1])
    test = lambda w: int(hashlib.sha256(w.encode()).hexdigest(), 16) % 5 == 0
    words = sorted(w for w in gold if test(w) == (a.split == "test"))
    if not words:
        sys.exit("no gold words")
    # a look is counted by the words, not by how the path of the list was typed
    looks, sha = os.path.join(ROOT, "tests", "locked", "LOOKS.tsv"), hashlib.sha256("\n".join(words).encode()).hexdigest()
    words = [w for w in words if not left_out(a.code, w)]
    if a.split == "test" and not a.again:
        seen = [r[:2] for r in (l.split("\t") for l in open(looks, encoding="utf8")) if len(r) > 2 and r[2] == sha]
        if seen:
            sys.exit(f"these test words were scored before ({'; '.join(' '.join(r) for r in seen)}): they are dev now (docs/test-hygiene.md)")
    sys.path.insert(0, HERE)
    fold = raw = lambda s: s
    try:
        m = importlib.import_module("collapse_" + a.code.replace("-", "_"))
        if hasattr(m, "collapse"):
            fold = m.collapse
        else:
            def fold(s, pairs=m.PAIRS):
                for x, y in pairs:
                    s = s.replace(x, y)
                return s
        # marks that the broad fold drops (half length, centring) but that say something in this gold
        raw = getattr(m, "collapse_marks", raw)
    except ImportError:
        pass
    env = dict(os.environ, POLYG2P_RULES=RULES)
    systems = {"polyg2p": run([CLI, a.code, "--words"], words, env)}
    if a.espeak:
        import espeakng_loader
        from phonemizer.backend.espeak.wrapper import EspeakWrapper
        EspeakWrapper.set_library(espeakng_loader.get_library_path())
        EspeakWrapper.set_data_path(espeakng_loader.get_data_path())
        from phonemizer.backend import EspeakBackend
        from phonemizer.separator import Separator
        b = EspeakBackend(a.espeak, with_stress=True, language_switch="remove-flags")
        systems["espeak"] = b.phonemize(words, separator=Separator(phone="", word=" "), strip=True)
    print(f"[{a.code}] {a.split}: {len(words)} words from {' '.join(os.path.basename(f) for f in files)}")
    report = []
    for name, out in systems.items():
        lang = lambda s: broad(fold(broad(raw(unicodedata.normalize("NFD", s)))))
        for label, f in [("broad", broad), ("lang", lang)] + ([("blind", lambda s: re.sub(a.blind, "", lang(s)))] if a.blind else []):
            ok = err = tot = 0
            pairs, bad = collections.Counter(), []
            for w, p in zip(words, out):
                p2 = phones(f(p.rstrip(".,!?;:")))
                best = min(((*edit_ops(p2, phones(f(g))), phones(f(g))) for g in gold[w]), key=lambda t: t[0])
                ok += best[0] == 0
                err += best[0]
                tot += max(len(best[2]), 1)
                if best[0]:
                    pairs.update(best[1])
                    bad.append((w, "".join(p2), "".join(best[2])))
            report.append(f"{name} {label} acc {ok / len(words):.1%} PER {err / tot:.1%}")
            print(f"  {name:8} {label:6} word acc {ok / len(words):6.1%}   PER {err / tot:6.1%}")
        if a.stress:
            hit = n = 0
            for w, p in zip(words, out):
                g = {stress_at(x) for x in gold[w]} - {None}
                if g:
                    n += 1
                    hit += stress_at(p) in g
            print(f"  {name:8} stress {hit / n:.1%} of {n} words with a mark" if n else f"  {name:8} stress: the gold has no marks")
            if n:
                report.append(f"{name} stress {hit / n:.1%} (n {n})")
        if name == "polyg2p" and a.split == "dev":
            if a.pairs:
                print("  ours -> gold (count):  " + "   ".join(f"{x}->{y} {c}" for (x, y), c in pairs.most_common(a.pairs)))
            if a.find:
                bad = [b for b in bad if re.search(a.find, b[0])]
            # an even sample over the alphabet
            n = len(bad) if a.find else a.show
            for w, p, g in bad[:: max(1, len(bad) // max(n, 1))][:n]:
                print(f"    {w}\t{p}\t{g}")
    if a.split == "test":
        # paths relative to the folder that holds the gold folder
        base = os.path.dirname(os.path.abspath(SRC)) + os.sep
        named = [os.path.abspath(f).removeprefix(base) if os.path.exists(f) else f for f in files]
        named = [os.path.basename(f) if os.path.isabs(f) else f for f in named]
        with open(looks, "a", encoding="utf8") as f:
            f.write(f"{datetime.date.today()}\t{'+'.join(named)} words sha256%5==0\t{sha}\t-\t-\trule file {a.code}: {'; '.join(report)} (n {len(words)})\n")


if __name__ == "__main__":
    main()
