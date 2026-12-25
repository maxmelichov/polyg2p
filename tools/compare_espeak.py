# /// script
# requires-python = ">=3.10"
# dependencies = ["phonemizer", "espeakng-loader"]
# ///
"""polyg2p and espeak-ng on the development words of the rule-file languages, by three yardsticks: `own` (the folds of tools/collapse_CODE.py, made for
polyg2p's output), `wide` (tools/wide_fold.py, one coarse fold for every language and both systems) and the phone errors after `wide`.

    cargo build --release
    POLYG2P_SRC=<folder of WikiPron lists> uv run tools/compare_espeak.py [CODE ...]

Writes docs/espeak_folded.tsv (all rule files whose gold list is there and that espeak-ng has a voice for), which
tools/languages_table.py turns into a table. Only words with sha256 % 5 != 0 are read, so no test word is spent on it.
"""
import collections
import functools
import hashlib
import importlib
import os
import re
import sys
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import espeakng_loader  # noqa: E402
import eval_rules as E  # noqa: E402
from phonemizer.backend.espeak.wrapper import EspeakWrapper  # noqa: E402
from wide_fold import wide  # noqa: E402

EspeakWrapper.set_library(espeakng_loader.get_library_path())
EspeakWrapper.set_data_path(espeakng_loader.get_data_path())
from phonemizer.backend import EspeakBackend  # noqa: E402
from phonemizer.separator import Separator  # noqa: E402

OUT = os.path.join(E.ROOT, "docs", "espeak_folded.tsv")
VOICE = {"grc-koine": "grc", "grc-koine4": "grc", "grc-byz": "grc", "fa": "fa", "qu": "qu", "quy": "qu", "cy-south": "cy", "nn": "nb", "chr": "chr-US-Qaaa-x-west"}
LIST = {"tn": "nchlt_tsn"}  # where the header names no list and wikt_CODE is not the one: the NCHLT dictionary
DATA = os.path.join(E.ROOT, "bindings", "python", "python", "polyg2p", "data")

# espeak-ng spells a word out when it does not know the code point: it wants the precomposed Indic letters, which NFC takes apart, and the ASCII apostrophe
WHOLE = {unicodedata.normalize("NFC", chr(c)): chr(c) for c in [*range(0x958, 0x960), 0x9DC, 0x9DD, 0x9DF, 0xA33, 0xA36, 0xA59, 0xA5A, 0xA5B, 0xA5E, 0xB5C, 0xB5D]}


def for_espeak(w):
    for a, b in WHOLE.items():
        w = w.replace(a, b)
    return re.sub("[ʼ’‘ꞌʻ]", "'", w)


def main():
    voices = set(EspeakBackend.supported_languages())
    old = dict((l.split("\t")[0], l) for l in open(OUT, encoding="utf8")) if os.path.exists(OUT) and len(sys.argv) > 1 else {}
    rows = {}
    for f in sorted(os.listdir(E.RULES)):
        code = f[:-6]
        voice = VOICE.get(code, code)
        if voice not in voices or len(sys.argv) > 1 and code not in sys.argv[1:]:
            continue
        head = open(os.path.join(E.RULES, f), encoding="utf8").read()
        E.TONE_LETTERS = False
        gold = collections.defaultdict(set)
        for g in (re.search(r"^gold\s*=\s*(.+)$", head, re.M) or [0, LIST.get(code, "wikt_" + code)])[1].split("//")[0].split():
            p = os.path.join(E.SRC, g + ("" if g.endswith(".tsv") else ".tsv"))
            for line in open(p, encoding="utf8") if os.path.exists(p) else ():
                w, x = (line.rstrip("\n").split("\t") + [""])[:2]
                w = unicodedata.normalize("NFC", w).strip()
                if x and w and not re.search(r"[\s\d]", w) and w[0] != "-" and w[-1] != "-" and int(hashlib.sha256(w.encode()).hexdigest(), 16) % 5:
                    gold[w].add(x)
        if len(gold) < 20:
            continue
        words = sorted(gold)
        try:
            m = importlib.import_module("collapse_" + code.replace("-", "_"))
            own = m.collapse if hasattr(m, "collapse") else lambda s, m=m: functools.reduce(lambda a, p: a.replace(*p), m.PAIRS, s)
            raw = getattr(m, "collapse_marks", lambda s: s)
        except ImportError:
            own = raw = lambda s: s  # noqa: E731
        lang = lambda s: E.broad(own(E.broad(raw(unicodedata.normalize("NFD", s)))))  # noqa: E731
        out = {
            "polyg2p": E.run([E.CLI, code, "--words", "--data", DATA], words, dict(os.environ, POLYG2P_RULES=E.RULES)),
            "espeak": EspeakBackend(voice, with_stress=True, language_switch="remove-flags").phonemize([for_espeak(w) for w in words], separator=Separator(phone="", word=" "), strip=True, njobs=1),
        }
        cell = {}
        for who, o in out.items():
            for name, fold in (("own", lang), ("wide", wide)):
                ok = err = tot = 0
                for w, x in zip(words, o):
                    x = fold(x.rstrip(".,!?;:"))
                    g = [fold(y) for y in gold[w]]
                    ok += x in g
                    if name == "wide":
                        n, b = min(((E.edit_ops(list(x), list(y))[0], len(y)) for y in g), key=lambda t: t[0])
                        err, tot = err + n, tot + max(b, 1)
                cell[who, name] = f"{100 * ok / len(words):.1f}"
                if name == "wide":
                    cell[who, "per"] = f"{100 * err / tot:.1f}"
        r = [code, voice, str(len(words))] + [cell[a, b] for b in ("own", "wide", "per") for a in ("polyg2p", "espeak")]
        if float(r[-1]) > 95:  # a voice without its dictionary
            print(code, "espeak-ng does not read it")
            continue
        rows[code] = "\t".join(r) + "\n"
        print(rows[code], end="", flush=True)
    rows = {**old, **rows}
    rows.pop("code", None)
    with open(OUT, "w", encoding="utf8") as h:
        h.write("code\tvoice\tdev words\town polyg2p\town espeak-ng\twide polyg2p\twide espeak-ng\twide errors polyg2p\twide errors espeak-ng\n")
        h.writelines(rows[c] for c in sorted(rows))


if __name__ == "__main__":
    main()
