# /// script
# requires-python = ">=3.10"
# dependencies = ["pycountry"]
# ///
"""Compare the sounds a rule file writes with the inventories of PHOIBLE 2.0 for the same language.

    cargo build --release
    uv run tools/rule_inventory.py [CODE ...] [--status unmeasured] [--text DIR] [--all]

For every data/rules/<code>.rules with an ISO 639-3 code that PHOIBLE knows, two lists:
  extra     sounds the file writes that no inventory of the language has, neither as a phoneme nor as an allophone, each with an example;
            with running text only those that make up more than --share of its sounds, so that the letters of loans do not fill the list
  missing   phonemes in every inventory of the language that the file never writes
The words read are the left sides of [map], alone and beside vowels of the file, the words of [words] and [num], and the running text
DIR/<code>.txt if there is one (the UDHR, headwords of a dictionary). Notation is folded on both sides (length, dentals, tie bars, ɡ, r-sounds of one kind, mid vowels),
and an extra sound cancels a missing one of the same group in NEAR (the file writes t where the inventory has tʰ and no t). ŋ, w and j are no
extras: they are the usual allophones of n, u and i.
Files with status `measured` are left out unless named, or asked for with --status or --all: transcriptions say more about them.
Differences that were looked at and are right as they stand are in tools/rule_inventory_ok.tsv (code, extra|missing, sounds, reason) and are not
shown without --all. PHOIBLE is CC BY-SA 3.0: it is downloaded to --phoible and nothing of it enters the repository.
"""
import argparse
import collections
import csv
import os
import re
import subprocess
import unicodedata
import urllib.request

import pycountry

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RULES = os.environ.get("POLYG2P_RULES", os.path.join(ROOT, "data", "rules"))
CLI = os.environ.get("G2P_CLI", os.path.join(ROOT, "target", "release", "g2p"))
OK = os.path.join(ROOT, "tools", "rule_inventory_ok.tsv")
URL = "https://raw.githubusercontent.com/phoible/dev/v2.0/data/phoible.csv"
# codes of macrolanguages and scripts -> the ISO codes of the varieties in PHOIBLE
MORE = {
    "ay": "ayr ayc", "ff": "fuc fuf fuv ffm fub fuh fue fuq fui", "ku": "kmr", "gn": "gug gun", "se": "sme", "kv": "kpv", "sc": "src sro", "oj": "ojg ojb ojc otw ciw",
    "cr": "crk", "qu": "quz quy", "ik": "esi esk", "iu": "ike ikt", "za": "zyb zch", "mg": "plt", "sq": "als aln", "yi": "ydd", "ak": "twi fat aka", "raj": "mwr rwr",
    "bua": "bxr", "bik": "bcl", "mn": "khk", "fa": "pes prs", "uz": "uzn", "az": "azj azb", "ne": "npi", "or": "ory", "lv": "lvs", "ms": "zsm", "ps": "pbu pst pbt",
    "kok": "gom knn", "doi": "dgo", "lah": "pnb", "cu": "chu", "ast": "ast", "sw": "swh", "ug-latn": "uig", "ug-cyrl": "uig", "kk-latn": "kaz", "kk-arab": "kaz", "ky-arab": "kir",
    "az-cyrl": "azj azb", "crh-cyrl": "crh", "kaa-cyrl": "kaa",
}
# one letter for sounds that inventories and rule files write in different ways without a difference in meaning
FOLD = str.maketrans({"g": "ɡ", "ɾ": "r", "ɹ": "r", "ɻ": "ɽ", "ʀ": "ʁ", "ɑ": "a", "ɐ": "a", "ɛ": "e", "ɔ": "o", "ɪ": "i", "ʊ": "u", "ʏ": "y", "œ": "ø", "ɵ": "ø", "ɤ": "ɯ", "ɘ": "ə",
                      "ɜ": "ə", "ʌ": "ə", "ɨ": "ɯ", "ʉ": "u", "ʋ": "v", "ɦ": "h", "χ": "x", "ç": "x", "ʝ": "j", "ɕ": "ʃ", "ʑ": "ʒ", "ʂ": "ʃ", "ʐ": "ʒ", "ʈ": "ʈ", "ʍ": "w", "ɥ": "w", "ɒ": "a", "æ": "æ",
                      "ɱ": "m", "ɟ": "ɟ", "ɫ": "l", "ʟ": "l", "ʱ": "ʰ", "β": "v", "ɸ": "f", "ʔ": "ʔ", "ɬ": "ɬ"})
NEAR = ["p pʰ b", "t tʰ d ð", "k kʰ ɡ c", "q qʰ ɢ ʁ", "ts tsʰ dz s", "tʃ tʃʰ dʒ ʈʃ ʈʃʰ c ɟ ʃ", "ʃ ʈʃ s", "dʒ ɖʒ ɟ ʒ dz j", "v w b", "f pʰ", "x h ħ kʰ", "h ʔ", "ɣ ʁ ɰ ɡ", "ə ɯ a e o", "e i æ", "o u", "y u ø i", "ŋ ɴ",
        "r ɽ l ʁ", "ʎ l j lʲ", "ɲ nʲ n", "ɳ n", "ʕ ʡ ʁˤ", "ħ ʜ xˤ"]
LIG = {"ʦ": "ts", "ʣ": "dz", "ʧ": "tʃ", "ʤ": "dʒ", "ʨ": "tɕ", "ʥ": "dʑ"}
KEEP = {"̃", "̩", "̥"}  # nasal, syllabic, voiceless


def fold(p):
    p = unicodedata.normalize("NFD", p)
    p = "".join(LIG.get(c, c) for c in p)
    p = re.sub(r"[ˈˌːˑ.˥˦˧˨˩˞]", "", p)
    p = "".join(c for c in p if not (unicodedata.combining(c) and c not in KEEP)).translate(FOLD)
    p = re.sub("^[ⁿᵐᵑᶮᶯ]", "", p)  # a prenasalised stop: nasal and stop
    return p.replace("tç", "tʃ").replace("dʝ", "dʒ").replace("c", "tʃ") if len(p) < 3 else p


def phones(s):
    """The segments of a transcription; affricates written without a tie bar are put together again."""
    out = []
    for c in unicodedata.normalize("NFD", "".join(LIG.get(c, c) for c in s)):
        if out and (unicodedata.combining(c) or c in "ʰʲʷˠˤʼːˑʱˀ"):
            out[-1] += c
        elif out and c in "sʃʂɕ" and out[-1][0] in "tʈ" or out and c in "zʒʐʑ" and out[-1][0] in "dɖ":
            out[-1] += c
        elif c.isalpha() and c not in "ˈˌ" or c in "ʔǀǁǂǃ":
            out.append(c)
    return out


def header(txt):
    h = txt[: txt.find("\n[")]
    return {m[1]: m[2].split("//")[0].strip() for m in re.finditer(r"^(\w+)\s*=\s*(.+)$", h, re.M)}


def isos(code, h):
    if code in MORE:
        return MORE[code].split()
    out = []
    for c in [code] + h.get("alias", "").split():
        lang = pycountry.languages.get(alpha_2=c) if len(c) == 2 else pycountry.languages.get(alpha_3=c) if len(c) == 3 else None
        if lang:
            out.append(lang.alpha_3)
    return list(dict.fromkeys(out))


def words(code, txt, textdir):
    sec, left, w = "", [], []
    for line in txt.splitlines():
        line = re.sub(r"(^| )//.*", "", line).strip()
        if m := re.match(r"\[(\w+)\]$", line):
            sec = m[1]
        elif sec == "map" and " > " in line:
            a = [line.split(" > ")[0]]
            while m := re.search(r"\(([^()]*)\)", a[0]):  # (a|b)c -> ac bc
                a = [x[: m.start()] + y + x[m.end() :] for x in a for y in m[1].split("|")] if len(a) == 1 else a[:1] and [x.replace(m[0], y, 1) for x in a for y in m[1].split("|")]
            left += [x for x in a if re.fullmatch(r"[^{}\[\]()#~\\*?+|]+", x) and x == x.lower()]
        elif sec == "words" and " " in line:
            w.append(line.split()[0])
        elif sec == "num" and ":" in line:
            w += re.findall(r"[^\W\d_]+", line.split(":", 1)[1])
    vowels = [a for a in left if unicodedata.normalize("NFD", a)[0] in "aeiouаеиоуაეიოუɛɔ"][:6] or left[:1]
    out = left + [v + a + v for a in left for v in vowels[:3]] + [a + v for a in left for v in vowels] + w
    f = os.path.join(textdir, code + ".txt") if textdir else ""
    text = re.findall(r"[^\W\d_][^\s\d.,;:!?()\[\]«»“”\"/]*", open(f, encoding="utf8").read())[:20000] if f and os.path.exists(f) else []
    return list(dict.fromkeys(out)), collections.Counter(text) if len(text) > 60 else {}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("codes", nargs="*")
    ap.add_argument("--status")
    ap.add_argument("--text", default="")
    ap.add_argument("--share", type=float, default=0.01)
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--phoible", default=os.path.join(ROOT, "sources", "phoible-2.0.csv"))
    a = ap.parse_args()
    if not os.path.exists(a.phoible):
        os.makedirs(os.path.dirname(a.phoible), exist_ok=True)
        urllib.request.urlretrieve(URL, a.phoible)
    inv = collections.defaultdict(lambda: collections.defaultdict(set))
    allo = collections.defaultdict(set)
    for r in csv.DictReader(open(a.phoible, encoding="utf8", newline="")):
        if r["SegmentClass"] == "tone":
            continue
        alts = r["Phoneme"].split("|")
        if r["Marginal"] != "TRUE":
            inv[r["ISO6393"]][r["InventoryID"]].add(frozenset(fold(x) for x in alts))
        allo[r["ISO6393"]] |= {fold(c) for x in alts if len(x) > 1 for c in phones(x)} | {fold(x) for x in alts + ([] if r["Allophones"] == "NA" else r["Allophones"].split())}
    known = collections.defaultdict(set)
    if os.path.exists(OK):
        for line in open(OK, encoding="utf8"):
            c = line.rstrip("\n").split("\t")
            if len(c) == 4 and not line.startswith("#"):
                known[c[0], c[1]] |= set(c[2].split())
    n = collections.Counter()
    for f in sorted(os.listdir(RULES)):
        code = f[:-6]
        if a.codes and code not in a.codes:
            continue
        txt = open(os.path.join(RULES, f), encoding="utf8").read()
        h = header(txt)
        if h.get("status", "measured") != a.status if a.status else not a.codes and not a.all and h.get("status", "measured") == "measured":
            continue
        n["files"] += 1
        if "spelling_of" in h:
            n["second scripts, not compared"] += 1
            continue
        iso = [i for i in isos(code, h) if i in inv]
        if not iso:
            n["not in PHOIBLE"] += 1
            if a.codes:
                print(code, h["name"], "is not in PHOIBLE")
            continue
        w, text = words(code, txt, a.text)
        w = list(dict.fromkeys(w + list(text)))
        p = subprocess.run([CLI, code, "--words"], input="\n".join(w) + "\n", capture_output=True, text=True, env=dict(os.environ, POLYG2P_RULES=RULES))
        ours = collections.defaultdict(collections.Counter)
        for x, y in zip(w, p.stdout.split("\n")):
            for s in map(fold, phones(y)):
                if s:
                    ours[s][x] += text.get(x, 0) if text else 1
        total = sum(sum(c.values()) for c in ours.values())
        have = set(ours)
        parts = {c for s in have for c in phones(s)} | have | {s.replace("̃", "") for s in have}
        extra = [s for s in ours if not any(s in allo[i] or s.replace("̃", "") in allo[i] for i in iso)]
        # a palatalised, labialised or aspirated sound beside the plain one is a cluster in one description and a sound in the other
        extra = [s for s in extra if not (len(s) > 1 and s[-1] in "ʲʷʰʼ" and any(s[:-1] in allo[i] for i in iso) and s[-1] in "ʲʷ")]
        if text:
            extra = [s for s in extra if sum(ours[s].values()) > a.share * total]
        lists = [x for i in iso for x in inv[i].values()]
        common = [x for x in lists[0] if all(any(x & y for y in l) for l in lists[1:])]
        missing = ["/".join(sorted(x)) for x in common if not (x & parts) and not any(len(s) > 1 and s[-1] in "ʲʷ" and s[:-1] in have for s in x) and not any(len(phones(s)) > 1 for s in x)]
        if not a.all:
            extra = [s for s in extra if s not in known[code, "extra"]]
            missing = [s for s in missing if s not in known[code, "missing"]]
        extra = [s for s in extra if s not in ("ŋ", "w", "j")]
        for g in NEAR:
            g = set(g.split())
            for e in [e for e in extra if e in g]:
                m = [m for m in missing if g & set(m.split("/"))]
                if m:
                    extra.remove(e)
                    missing.remove(m[0])
        # a whole series written with another mark (plain for aspirated, ʱ for h) is one difference of notation
        for a_, b_ in (("ʰ", ""), ("ˤ", ""), ("\u0303", ""), ("ˀ", ""), ("ʼ", ""), ("ʷ", ""), ("ʲ", "")):
            missing = [m for m in missing if not all(a_ in x and x.replace(a_, b_) in have for x in m.split("/"))] if sum(a_ in m for m in missing) > 2 else missing
        n["compared"] += 1
        n["different"] += bool(extra or missing)
        if extra or missing:
            e = " ".join(f"{s}({ours[s].most_common(1)[0][0]}" + (f" {sum(ours[s].values()) / total:.1%})" if text else ")") for s in sorted(extra, key=lambda s: -sum(ours[s].values())))
            print(f"{code}\t{h['name']}\t{h.get('status', 'measured')}\t{len(lists)} inventories\textra: {e or '-'}\tmissing: {' '.join(sorted(missing)) or '-'}")
    print(", ".join(f"{k} {v}" for k, v in n.items()))


if __name__ == "__main__":
    main()
