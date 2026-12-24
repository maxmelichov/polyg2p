"""Roots with their stress and final glottal stop for the Philippine rule files bcl, hil, ilo and war: writes the classes RF, RP, RG, RH.

Lists, both CC BY 4.0, clones under --clones: github.com/lexibank/acd (Austronesian Comparative Dictionary) and
github.com/lexibank/abvd (Austronesian Basic Vocabulary Database, for words the first one does not have).
Kept: words of three letters or more with one reading in both lists together, or one that both have against a single other entry, no derived form of another word of the list, and only where the rest of the
file, with the lists in it, reads them otherwise. ADD: words that a root with a prefix or the linker -ng would hit, and common ones that the stress rule
misses. DROP: words spelled like a more common one of another reading (basâ wet, basa read). F last syllable, P the one before it, H and G the same with a glottal stop.

usage: G2P_CLI=target/release/g2p uv run tools/acd_roots.py --clones DIR [bcl hil ilo war]
"""
import argparse
import csv
import os
import re
import subprocess
import unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CLI = os.environ.get("G2P_CLI", os.path.join(ROOT, "target", "release", "g2p"))
RULES = os.environ.get("POLYG2P_RULES", os.path.join(ROOT, "data", "rules"))
LANGS = {"acd": {"19755": "bcl", "244": "bcl", "623": "hil", "279": "ilo", "19275": "war"}, "abvd": {"47": "bcl", "1208": "bcl", "193": "hil", "467": "hil", "288": "ilo", "513": "war", "783": "war"}}
SIGN = {(-1, False): "F", (-2, False): "P", (-2, True): "G", (-1, True): "H"}
VOWEL = "[aeiouɛɔ]"
ADD = {
    "bcl": {"P": "tabang orden apostol"},
    "hil": {"P": "magulang"},
    "ilo": {"F": "kasta pintas urnong ania"},
}
DROP = {"bcl": "basa magbasa", "hil": "basa magbasa tubo tubu", "ilo": "baka kua sapa nabasa"}


def readings(form, lang):
    """The words of an entry, as people write them, with (syllable from the end, final glottal stop)."""
    for part in re.split("[,~/;]", re.sub(r"\(.*?\)|[<>]", "", form)):
        n = unicodedata.normalize("NFD", part.strip().lower())
        if not n or re.search(r"[\s*_]|^-|-$", n):
            continue
        n = n.replace("-", "").replace("ŋ", "ng").replace("n\u0303", "ny").replace("'", "ʔ").replace("’", "ʔ")
        n = n.replace("ə", "e") if lang == "ilo" else n
        vowels, marks = [m.start() for m in re.finditer("[aeiou]", n)], [(m.start(), m[0]) for m in re.finditer("[\u0300-\u0302]", n)]
        core = re.sub("[\u0300-\u0302]", "", n)
        if len(marks) != 1 or len(vowels) < 2 or re.search("[^a-zʔ]|[cq]", core):  # c, q: Spanish spelling
            continue
        at, mark = marks[0]
        syl, stop = sum(v < at for v in vowels) - 1 - len(vowels), core.endswith("ʔ")
        if mark != "\u0301":  # basâ, dilà: the spelling of the Philippine norms
            if syl != -1 or not n.endswith(mark):
                continue
            syl, stop = (-1 if mark == "\u0302" else -2), True
        core = re.sub("(?<=[^aeiou])ʔ(?=[aeiou])", "-", core.strip("ʔ"))
        yield core.replace("ʔ", ""), (syl, stop)


def table(clones, lang):
    out = {}  # word: reading: the lists of its entries
    for src, ids in LANGS.items():
        with open(os.path.join(clones, src, "cldf", "forms.csv"), encoding="utf8") as f:
            for r in csv.DictReader(f):
                if ids.get(r["Language_ID"]) == lang:
                    for w, x in readings(r["Value"], lang):
                        out.setdefault(w, {}).setdefault(x, []).append(src)
    for w, x in out.items():
        sure = [r for r, k in x.items() if len(set(k)) == 2 and sum(map(len, x.values())) - len(k) == 1]
        out[w] = list(x) if len(x) == 1 else sure
    out = {w: x[0] for w, x in out.items() if len(x) == 1 and len(w) > 2 and x[0] in SIGN and w not in DROP.get(lang, "").split()}
    place = {k: x for x, k in SIGN.items()}
    return {**out, **{w: place[k] for k, row in ADD.get(lang, {}).items() for w in row.split()}}


def read(lang, words):
    p = subprocess.run([CLI, lang, "--words"], input="\n".join(words) + "\n", capture_output=True, text=True, check=True, env=dict(os.environ, POLYG2P_RULES=RULES))
    out = []
    for s in p.stdout.split("\n")[: len(words)]:
        v = [m.start() for m in re.finditer(VOWEL, s)]
        out.append((sum(i < s.find("ˈ") for i in v) - len(v), s.endswith("ʔ")))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--clones", required=True)
    ap.add_argument("lang", nargs="*", default=["bcl", "hil", "ilo", "war"])
    a = ap.parse_args()
    for lang in a.lang or ["bcl", "hil", "ilo", "war"]:
        path = os.path.join(RULES, lang + ".rules")
        with open(path, encoding="utf8") as f:
            text = f.read()
        empty = re.sub(r"^(R[FPGH] =).*$", r"\1 ‡", text, flags=re.M)
        with open(path, "w", encoding="utf8") as f:
            f.write(empty)
        words = table(a.clones, lang)
        pre, suf = ([""] + re.search(rf"^{k} = (.*)$", text, re.M)[1].split() for k in ("PX", "SX"))

        def derived(w):
            for p in pre:
                for s in suf:
                    r = w[len(p) : len(w) - len(s)]
                    if p + s and w.startswith(p) and w.endswith(s) and r in words and (words[r][0], words[r][1] and not s) == words[w]:
                        return True
            return False

        keep = {w: x for w, x in words.items() if not derived(w)}
        if lang == "hil":  # last syllable: u in the lists, o or u in texts
            for w, x in list(keep.items()):
                m = re.fullmatch("(.*)u([^aeiou]*)", w)
                if m:
                    keep.setdefault(m[1] + "o" + m[2], x)
        known = set(re.findall(r"^(\S+) \S+$", text.split("\n[words]\n")[1].split("\n[")[0], re.M))
        every = {w: x for w, x in sorted({**words, **keep}.items()) if w not in known}

        def misread(some):
            return {w for w, x in zip(some, read(lang, some)) if x != every[w]}

        def write(row):
            new = text
            for k in "FPGH":
                new = re.sub(rf"^R{k} =.*$", f"R{k} = {' '.join(w for w in every if w in row and SIGN[every[w]] == k) or '‡'}", new, flags=re.M)
            with open(path, "w", encoding="utf8") as f:
                f.write(new)

        rows = misread([w for w in every if w in keep])
        write(rows)
        rows |= misread(list(every))  # hit by a root with a prefix or suffix
        write(rows)
        dead = misread(sorted(rows))  # another rule of the file wins
        write(rows - dead)
        print(lang, len(rows - dead), "not read as listed:", *sorted(misread(list(every))))


if __name__ == "__main__":
    main()
