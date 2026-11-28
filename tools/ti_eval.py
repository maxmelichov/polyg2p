"""Tigrinya: phone error rate of polyg2p against Wiktionary (kaikki.org extract of en.wiktionary, CC BY-SA 4.0).

  ti_eval.py build KAIKKI.jsonl   writes tests/ti_kaikki_dev.tsv and tests/ti_kaikki_test.tsv (word, gold phones, source)
  ti_eval.py score FILE.tsv [--show N]
  ti_eval.py table ti_conv_ipa.txt   every fidel against HornMorpho's table (hm/morpho/geez/ti_conv_ipa.txt, Gasser; eval only)

Gold: the entry's IPA where it has one, else its romanization (the `romanization` form: ä ə ʾ ʿ ḥ ḳ ṭ ṣ č š ñ ...) read
phone by phone into IPA by the fixed table ROM below. A romanization is a transliteration, not a pronunciation, so it is
an agreement measure; both gold kinds are scored without length (fidel does not write gemination and the engine does
not predict it), and the glottal stop is scored. Words with a space and entries with two different romanizations that
disagree are left out. Split: md5(word) % 2, 0 = dev, 1 = test. The 27 words that have IPA are dev whatever their hash: the
rules were tuned on them.
"""
import hashlib, json, os, subprocess, sys, unicodedata

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
CLI = os.environ.get("G2P_CLI", os.path.join(ROOT, "target", "release", "g2p"))

# one romanization letter (NFC, after the digraph merge below) -> IPA
ROM = {"ä": "ɐ", "ə": "ɨ", "a": "a", "e": "e", "i": "i", "o": "o", "u": "u", "ʾ": "ʔ", "ʿ": "ʕ", "‘": "ʕ", "ʻ": "ʕ", "ḥ": "ħ", "ḫ": "h", "x": "x",
       "ḳ": "kʼ", "ṭ": "tʼ", "ṗ": "pʼ", "ṣ": "sʼ", "ś": "s", "č": "tʃ", "č̣": "tʃʼ", "ǧ": "dʒ", "š": "ʃ", "ž": "ʒ", "ñ": "ɲ", "ŋ": "ŋ", "y": "j", "g": "ɡ",
       "b": "b", "d": "d", "f": "f", "h": "h", "k": "k", "l": "l", "m": "m", "n": "n", "p": "p", "q": "kʼ", "r": "r", "s": "s", "t": "t", "v": "v", "w": "w",
       "z": "z", "c": "tʃ"}


ROM = {unicodedata.normalize("NFC", k): v for k, v in ROM.items()}


def rom_to_ipa(r):
    """romanization -> phone list without length, or None when a letter is not in ROM. A doubled consonant is one phone."""
    s = unicodedata.normalize("NFD", r.replace("ǝ", "ə"))
    # letters written with a combining mark: č̣ -> \x01, x̣ -> \x02 (ቐ), ṣ́ -> ṣ (ፀ), p̣ -> ṗ
    for a, b in (("c\u030c\u0323", "\x01"), ("c\u0323\u030c", "\x01"), ("c\u0323", "\x01"), ("x\u0323", "\x02"), ("s\u0323\u0301", "ṣ"), ("s\u0301\u0323", "ṣ"), ("p\u0323", "ṗ")):
        s = s.replace(a, b)
    s = unicodedata.normalize("NFC", s)
    out, i = [], 0
    while i < len(s):
        ch = s[i]
        if ch in "\x01\x02":
            ph = "tʃʼ" if ch == "\x01" else "xʼ"
        elif ch == "ʷ" or ch == "ʷ":
            if not out: return None
            out[-1] += "ʷ"; i += 1; continue
        else:
            ph = ROM.get(ch)
            if ph is None: return None
        if out and out[-1] == ph and ph not in "aeiouɐɨ": i += 1; continue   # geminate: one phone
        out.append(ph); i += 1
    return out


def phones(s):
    """IPA -> phones without length: ejective and labialization marks stay on their consonant."""
    s = unicodedata.normalize("NFD", s).replace("ɪ̯", "j").replace("æ", "ɐ").replace("ɾ", "r").replace("ə", "ɐ").replace("͡", "").replace("ʧ", "tʃ").replace("ʤ", "dʒ")
    for ch in "/[]().ˈ.":
        s = s.replace(ch, "")
    out = []
    for ch in s:
        if ch in "ʼʷ" and out: out[-1] += ch
        elif ch == "ː" or unicodedata.combining(ch) or ch.isspace(): continue
        else: out.append(ch)
    merged, i = [], 0
    while i < len(out):
        if i + 1 < len(out) and (out[i], out[i + 1][0]) in (("t", "ʃ"), ("d", "ʒ")):
            merged.append(out[i] + out[i + 1]); i += 2
        else: merged.append(out[i]); i += 1
    return [p.replace("g", "ɡ") for p in merged]


def edits(a, b):
    prev = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        cur = [i]
        for j, y in enumerate(b, 1): cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (x != y)))
        prev = cur
    return prev[-1]


def build(path):
    ipa, rom = {}, {}
    for l in open(path, encoding="utf-8"):
        r = json.loads(l); w = r["word"]
        if " " in w: continue
        for x in r.get("sounds", []):
            if "ipa" in x: ipa.setdefault(w, x["ipa"])
        for f in r.get("forms", []):
            if "romanization" in f.get("tags", []): rom.setdefault(w, []).append(f["form"])
    rows = []
    for w in sorted(set(ipa) | set(rom)):
        if w in ipa: g, src = "".join(phones(ipa[w])), "ipa"
        else:
            c = {"".join(p) for p in (rom_to_ipa(x) for x in rom[w]) if p}
            if len(c) != 1: continue
            g, src = c.pop(), "rom"
        h = int(hashlib.md5(w.encode()).hexdigest(), 16) % 2
        rows.append((w, g, src, "dev" if src == "ipa" or h == 0 else "test"))
    for part in ("dev", "test"):
        with open(os.path.join(ROOT, "tests", f"ti_kaikki_{part}.tsv"), "w", encoding="utf-8") as f:
            for w, g, src, p in rows:
                if p == part: f.write(f"{w}\t{g}\t{src}\n")
    print({p: sum(1 for r in rows if r[3] == p) for p in ("dev", "test")})


def score(path, show):
    gold = [l.rstrip("\n").split("\t") for l in open(path, encoding="utf-8")]
    hyp = subprocess.run([CLI, "ti", "--words"], input="\n".join(w for w, *_ in gold) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")[:-1]
    assert len(hyp) == len(gold)
    for name, keep in (("all", lambda s: True), ("ipa gold", lambda s: s == "ipa"), ("romanization gold", lambda s: s == "rom")):
        n = e = ok = k = 0; bad = []
        for (w, g, src), h in zip(gold, hyp):
            if not keep(src): continue
            gp, hp = phones(g), phones(h)
            d = edits(gp, hp); n += len(gp); e += d; k += 1; ok += d == 0
            if d: bad.append(f"{w} {g}|{h}")
        if k: print(f"{name:18s} words {k:4d} | PER {100 * e / n:5.2f}% | word acc {ok}/{k}")
        if show and bad and name == "all": print("\n".join(bad[:show]))


def table(path):
    """Each fidel read alone against HornMorpho's IPA table. The table writes the first order ɛ or ə (the engine: ɐ), ' for the
    ejective mark and w for the labialization (the engine: ʼʷ, ʷ), and a bare consonant for the sixth order."""
    import re
    gold = {}
    for tok in open(path, encoding="utf-8").read().split():
        k, _, v = tok.partition("=")
        if len(k) == 1 and "ሀ" <= k <= "ፚ": gold[k] = v.split(",")
    def norm(g):
        for a, b in (("'", "ʼ"), ("č", "tʃ"), ("š", "ʃ"), ("ň", "ɲ"), ("y", "j"), ("ǰ", "dʒ"), ("ž", "ʒ"), ("g", "ɡ"), ("ɛ", "ɐ"), ("ə", "ɐ")): g = g.replace(a, b)
        return re.sub("([kxtsbmlnrhfpvdzɡwʃʒɲʔʕħ]ʼ?)w", lambda m: m.group(1) + "ʷ", g)
    keys = list(gold)
    hyp = subprocess.run([CLI, "ti", "--words"], input="\n".join(keys) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")[:-1]
    bad = [(k, gold[k], h) for k, h in zip(keys, hyp) if unicodedata.normalize("NFC", h).replace("ʧ", "tʃ").replace("ʤ", "dʒ") not in [norm(x) for x in gold[k]]]
    print(f"{len(keys)} fidel, {len(bad)} differ", *bad)


if __name__ == "__main__":
    if sys.argv[1] == "build": build(sys.argv[2])
    elif sys.argv[1] == "table": table(sys.argv[2])
    else: score(sys.argv[2], int(sys.argv[sys.argv.index("--show") + 1]) if "--show" in sys.argv else 0)
