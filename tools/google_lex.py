#!/usr/bin/env python3
"""Google's Bengali, Nepali and Sinhala pronunciation dictionaries: scoring and conversion to polyg2p notation.

Source: https://github.com/google/language-resources, `<lang>/data/lexicon.tsv`, CC BY 4.0
(Copyright 2015-2018 Google Inc.). Put the three files in $GOOGLE_LEX/<lang>/data/lexicon.tsv.

Split by word: sha256(word) % 5 == 0 is `test` (score once per work line), the rest `dev`.

usage:
  google_lex.py export LANG OUT.tsv [--val OUT2.tsv]   training rows for src/bin/lettag_train.rs, dev words only
  google_lex.py score LANG [--split dev|test] [--bin CLI] [--data DIR] [--show N] [--diff OLD_CLI] [--espeak]
"""
from __future__ import annotations

import argparse
import collections
import hashlib
import os
import re
import subprocess
import unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HOME = os.environ.get("GOOGLE_LEX", os.path.expanduser("~/.cache/polyg2p-wt/bench/indic/google"))

BN = {"O": "ɔ", "E": "æ", "i^": "j", "u^": "w", "e^": "j", "o^": "w", "N": "ŋ", "c": "tʃ", "ch": "tʃʰ", "j": "ɟ", "jh": "ɟʰ",
      "T": "ʈ", "Th": "ʈʰ", "D": "ɖ", "Dh": "ɖʰ", "sh": "ʃ", "r": "ɾ", "g": "ɡ", "kh": "kʰ", "gh": "ɡʰ", "th": "tʰ", "dh": "dʰ",
      "bh": "bʰ", "ph": "pʰ"}
NE = {"ax": "ə", "aa": "a", "axn": "ə̃", "aan": "ã", "in": "ĩ", "un": "ũ", "en": "ẽ", "on": "õ", "axj": "əi", "aaj": "ai", "oj": "oi",
      "axw": "əu", "aaw": "au", "ew": "eu", "ow": "ou", "aawn": "ãu", "axwn": "ə̃u", "aajn": "ãi", "axjn": "ə̃i", "own": "õu", "ojn": "õi",
      "r": "ɾ", "tt": "ʈ", "tth": "ʈʰ", "dd": "ɖ", "ddh": "ɖʰ", "nn": "ɳ", "ng": "ŋ", "ts": "ts", "tsh": "tsʰ", "jh": "dz", "jhh": "dzʰ",
      "g": "ɡ", "gh": "ɡʰ", "kh": "kʰ", "th": "tʰ", "dh": "dʰ", "ph": "pʰ", "bh": "bʰ", "y": "j"}
SI = {"a": "ɐ", "y": "j", "g": "ɡ", "ᵑg": "ŋɡ", "ⁿd": "nd", "ⁿɖ": "nɖ", "ᵐb": "mb", "w": "ʋ", "c": "tʃ", "ɟ": "dʒ"}
MAPS = {"bn": BN, "ne": NE, "si": SI}


def convert(lang, pron):
    m = MAPS[lang]
    return "".join(m.get(p, p) for p in pron.split() if p != ".")


def fold(lang, w):
    """The spelling the letter tagger sees: letter + nukta as one character, joiners and (bn, ne) chandrabindu gone.
    Mirrored by `letters()` in src/bn.rs, ne.rs and si.rs."""
    if lang == "bn":
        w = w.replace("\u09af\u09bc", "\u09df").replace("\u09a1\u09bc", "\u09dc").replace("\u09a2\u09bc", "\u09dd")
        w = w.replace("\u09b0\u200d\u09cd\u09af", "\u09b0\u200d\u09af").replace("\u0981", "")
        return re.sub("\u200c|(?<!\u09b0)\u200d|\u200d(?!\u09af)", "", w)
    return w.replace("\u200c", "").replace("\u200d", "")


def tokens(lang, w, pron):
    """Phones as separate symbols, with bn off-glides written the way the module writes them."""
    m = MAPS[lang]
    p = [x for x in pron.split() if x != "."]
    out = []
    for i, x in enumerate(p):
        if lang == "bn" and x in ("o^", "u^"):
            onglide = i + 1 < len(p) and p[i + 1] in ("a", "i", "u", "e", "E", "o", "O")
            out.append("w" if onglide else ("o" if x == "o^" else "u"))
        else:
            out.append(m.get(x, x))
    return spell_norm(lang, w, out)


def spell_norm(lang, w, toks):
    """Two habits of the source that the output does not follow. ne, si: it doubles a consonant before another one
    (`put.trə`, `mad.dʰjə`), automatic in the language and not written by Wiktionary or espeak-ng. si: it writes a
    word-final long vowel long or short at random (ා: 1 702 long, 1 226 short), so length follows the spelling there."""
    if lang == "bn":
        return toks
    vow = "aeiouəæɐãõĩũẽ"
    if lang == "si":  # `r i a n` for `r i j a n`, රියන්
        toks = [t for i, x in enumerate(toks) for t in ([x, "j"] if x[0] == "i" and i + 1 < len(toks) and toks[i + 1][0] in vow else [x])]
    out = []
    for i, x in enumerate(toks):
        nxt, nn = toks[i + 1] if i + 1 < len(toks) else "", toks[i + 2] if i + 2 < len(toks) else ""
        if nxt and nn and x[0] not in vow and nn[0] not in vow and nxt in (x, x + "ʰ") and i > 0 and toks[i - 1][0] in vow:
            continue
        # long aspirates lose the first aspiration; a long voiceless affricate is stop + affricate (`tts`, `ttʃ`)
        if nxt == x and x.endswith("ʰ"):
            x = x[:-1]
        out.append(x[0] if x in ("ts", "tʃ", "dʒ") and nxt in (x, x + "ʰ") else x)
    if lang == "si" and out and out[-1][0] in "aɐiueoæ" and w[-1] in "ාෑීූේෝිුැොෙ":
        out[-1] = {"ා": "aː", "ැ": "æ"}.get(w[-1]) or out[-1][0].replace("ɐ", "a") + ("ː" if w[-1] in "ාෑීූේෝ" else "")
    return out


def rows(lang):
    """(word, pron) of every usable line, raw notation."""
    lo, hi = BLOCK[lang]
    for line in open(os.path.join(HOME, lang, "data", "lexicon.tsv"), encoding="utf8"):
        f = line.rstrip("\n").split("\t")
        if line.startswith("#") or len(f) < 2 or (len(f) > 2 and f[2].startswith("letter")):
            continue
        w = unicodedata.normalize("NFC", f[0].strip())
        if w and f[1].strip() and all(lo <= ord(c) <= hi or c in "\u200c\u200d" for c in w) and not any(unicodedata.category(c) == "Nd" for c in w):
            yield w, f[1].strip()


BLOCK = {"bn": (0x980, 0x9FF), "ne": (0x900, 0x97F), "si": (0xD80, 0xDFF)}


def nasal_kept(lang, w, pron):
    """si: the few rows that drop the nasal of a prenasalised letter (`u d u n ə` for උඳුන) are source errors."""
    return lang != "si" or not any(w.count(c) > sum(pron.count(x) for x in xs) for c, xs in {"ඳ": ("ⁿd", "n d"), "ඟ": ("ᵑg", "ŋ g"), "ඹ": ("ᵐb", "m b"), "ඬ": ("ⁿɖ", "n ɖ")}.items())


def export(lang, out, val):
    """Dev words, first reading each. With `val`, a fifth of dev is held back there (feature and size choices)."""
    seen = set()
    with open(out, "w") as o, open(val or os.devnull, "w") as v:
        for w, p in rows(lang):
            held = val and int(hashlib.sha256(("val" + w).encode()).hexdigest(), 16) % 5 == 0
            if is_test(w) or (w in seen and not held) or not nasal_kept(lang, w, p):
                continue
            seen.add(w)
            (v if held else o).write(fold(lang, w) + "\t" + " ".join(tokens(lang, w, p)) + "\n")


def load(lang):
    """{word: [readings in polyg2p symbols]}, native-script words only, letter names and spelled forms left out."""
    g = collections.defaultdict(list)
    for w, pron in rows(lang):
        p = convert(lang, pron)
        if p and p not in g[w]:
            g[w].append(p)
    return dict(g)


def is_test(w):
    return int(hashlib.sha256(w.encode()).hexdigest(), 16) % 5 == 0


DOUBLE = "([kɡtdʈɖpbmnlsɾʃjhʋwɳŋ])(\\1ʰ?)(?=[kɡtdʈɖpbmnlsɾʃjhʋw])(?!ʃ|ʒ|s|z)"


def norm(s, lang):
    """Shared broad notation: stress, length spelling and the nasal tilde (bn: not transcribed by the source) go;
    vowel quality, retroflexes, aspiration and gemination stay."""
    s = unicodedata.normalize("NFD", s)
    for a, b in [("ˈ", ""), ("ˌ", ""), ("͡", ""), ("ʧ", "tʃ"), ("ʤ", "dʒ"), ("ʦ", "ts"), ("ʣ", "dz"), ("g", "ɡ"), ("ʱ", "ʰ"), (" ", ""),
                 ("̯", ""), ("̪", "")]:
        s = s.replace(a, b)
    if lang == "bn":
        s = s.replace("̃", "").replace("ɽʰ", "ɾ").replace("ɽ", "ɾ").replace("dʒ", "ɟ").replace("ː", "").replace("w", "o").replace("j", "i")
        s = s.replace("ɛ", "æ").replace("ɹ", "ɾ").replace("r", "ɾ").replace("ɑ", "a")
        s = re.sub(r"ii(?=[aeouɔæ])", "i", s)
    elif lang == "ne":
        for a, b in [("ʌ", "ə"), ("ɪ", "i"), ("ʊ", "u"), ("ː", ""), ("ɽʰ", "ɖʰ"), ("ɽ", "ɖ"), ("r", "ɾ"), ("ʋ", "w"), ("ʃ", "s"), ("ʂ", "s"),
                     ("ɑ", "a"), ("ɐ", "ə"), ("ɔ", "o"), ("ɛ", "e")]:
            s = s.replace(a, b)
        s = re.sub("ɳ(?=[ʈɖ])", "n", s).replace("tsts", "tts").replace("dzdz", "ddz")
        s = re.sub(r"([kɡtdʈɖpb])ʰ(?=\1ʰ)", r"\1", s)
        s = re.sub(DOUBLE, r"\2", s)
    elif lang == "si":
        for a, b in [("ɐ", "a"), ("r", "ɾ"), ("ɪ", "i"), ("ʊ", "u"), ("w", "ʋ"), ("v", "ʋ"), ("c", "tʃ"), ("ɟ", "dʒ"), ("ᵐ", "m"), ("ⁿ", "n"), ("ᵑ", "ŋ"),
                     ("nɖ", "nɖ"), ("ɳ", "n"), ("ʌ", "a"), ("ɑ", "a"), ("ʒ", "dʒ"), ("ddʒ", "dʒ")]:
            s = s.replace(a, b)
        s = re.sub(r"([^aeiouæə])ː", r"\1\1", s)
        s = s.replace("tʃʃ", "ttʃ").replace("dʒʒ", "ddʒ").replace("tʃtʃ", "ttʃ").replace("dʒdʒ", "ddʒ")
        # notation: the source writes a closing glide where the others write a vowel (`majil` / `majl`, `paʋurə` / `paʋrə`)
        s = re.sub("i(?=[aeiouæə])", "ij", s)
        s = re.sub("ji(?![aeiouæə])", "j", s).replace("ʋu", "ʋ")
        s = re.sub("(?<=[aeiouæə])i", "j", re.sub("(?<=[aeiouæə])u", "ʋ", s))
        # word-final length is written both ways by the source; doubling before a consonant is automatic (spell_norm)
        s = re.sub(DOUBLE, r"\2", s.rstrip("ː"))
    return s


def edit(a, b):
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb)))
        prev = cur
    return prev[-1]


def run(cli, lang, words, data=None):
    out = subprocess.run([cli, lang] + (["--data", data] if data else []), input="\n".join(words) + "\n", capture_output=True, text=True, check=True).stdout
    return [o.rstrip(".,!?;:") for o in out.split("\n")[: len(words)]]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["score", "export"])
    ap.add_argument("lang", choices=list(MAPS))
    ap.add_argument("out", nargs="?")
    ap.add_argument("--val")
    ap.add_argument("--split", default="dev", choices=["dev", "test"])
    ap.add_argument("--bin", default=os.path.join(ROOT, "target", "release", "g2p"))
    ap.add_argument("--data", default=None)
    ap.add_argument("--show", type=int, default=0)
    ap.add_argument("--diff", default=None, help="older binary: list gained / lost words")
    ap.add_argument("--espeak", action="store_true")
    a = ap.parse_args()
    if a.cmd == "export":
        return export(a.lang, a.out, a.val)
    gold = load(a.lang)
    words = [w for w in gold if is_test(w) == (a.split == "test")]

    def score(preds):
        ok, e, n = {}, 0, 0
        for w, p in zip(words, preds):
            c = [norm(x, a.lang) for x in gold[w]]
            q = norm(p, a.lang)
            ok[w] = q in c
            e += 0 if ok[w] else min(edit(q, x) for x in c)
            n += min(len(x) for x in c)
        return ok, sum(ok.values()) / len(ok), e / n

    pr = run(a.bin, a.lang, words, a.data)
    ok, acc, per = score(pr)
    print(f"[{a.lang}] google {a.split} n={len(words)} polyg2p word acc {acc:.1%} PER {per:.1%}")
    if a.espeak:
        import espeakng_loader
        from phonemizer.backend.espeak.wrapper import EspeakWrapper
        EspeakWrapper.set_library(espeakng_loader.get_library_path())
        EspeakWrapper.set_data_path(espeakng_loader.get_data_path())
        from phonemizer.backend import EspeakBackend
        from phonemizer.separator import Separator
        pe = EspeakBackend(a.lang, with_stress=True, language_switch="remove-flags").phonemize(words, separator=Separator(phone="", word=" "), strip=True, njobs=1)
        _, x, y = score(pe)
        print(f"[{a.lang}] google {a.split} espeak word acc {x:.1%} PER {y:.1%}")
    if a.diff:
        old = run(a.diff, a.lang, words)
        ok0, acc0, _ = score(old)
        gain = [w for w in words if ok[w] and not ok0[w]]
        lost = [w for w in words if ok0[w] and not ok[w]]
        print(f"old {acc0:.1%}; gained {len(gain)} lost {len(lost)}")
        if a.split == "dev":
            m = dict(zip(words, zip(old, pr)))
            for w in lost[: a.show]:
                print("  LOST", w, *m[w], gold[w])
    elif a.show and a.split == "dev":
        bad = [(w, p) for w, p in zip(words, pr) if not ok[w]]
        step = max(1, len(bad) // a.show)
        for w, p in bad[::step][: a.show]:
            print("  ", w, norm(p, a.lang), "|", " / ".join(norm(x, a.lang) for x in gold[w]))


if __name__ == "__main__":
    main()
