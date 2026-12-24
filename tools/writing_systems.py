"""Write docs/writing-systems.md: what kind of writing every language has, what the spelling leaves out and how much context a reading needs.

The rows are in docs/writing-systems.tsv: code, name, script, kind, hidden, context, reads, gap, basis. Name, script and reads are empty where
the rule file says them (data/rules/*.rules); they are filled for the built-in languages and for files that read a second script.
Scores are those of docs/languages.md (tests/locked/LOOKS.tsv) and of the word table in the README.
Usage: uv run tools/writing_systems.py [--check]   (every rule file and every built-in language must have one row)"""
import collections
import csv
import pathlib
import re
import statistics
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from languages_table import ROOT, header, looks  # noqa: E402

DATA, OUT, RULES = ROOT / "docs/writing-systems.tsv", ROOT / "docs/writing-systems.md", ROOT / "data/rules"
COLUMNS = "code name script kind hidden context reads gap basis".split()
# varieties of a built-in language share its row
VARIETIES = "EnGb EnAu EnNz EnIn EnSc EnIe EnCa EsLa PtPt ViSouth ViCentral ZhTw".split()
KINDS = {
    "alphabet": (
        "Alphabets",
        "Letters for consonants and for vowels. Spanish *casa* is `kˈasa`: four letters, four sounds. Hangul (Korean, Jejueo) is counted here: its letters "
        "are only packed into syllable blocks. So are the spellings in Arabic letters that write their vowels, such as Uyghur and Sorani Kurdish.",
        "Letter rules, a stress rule, and a word list for what is left.",
    ),
    "abjad": (
        "Abjads",
        "Letters for consonants and long vowels; short vowels are left out or are optional marks. Persian کرم is *kerm* (worm), *karam* (generosity) "
        "or *kerem* (cream).",
        "A model that reads the sentence and puts the vowels back, then letter rules. Without a model, words need their vowel marks.",
    ),
    "abugida": (
        "Abugidas",
        "Every consonant letter carries a vowel of its own unless a sign changes or cancels it. Hindi क is *ka*, कि is *ki*; in राम *rām* the last *a* "
        "is written but not said.",
        "A syllable reader, a rule for the vowel that is dropped, consonant classes for tone; for scripts without spaces a word list to find the words.",
    ),
    "syllabary": (
        "Syllabaries",
        "One sign for one syllable. Cherokee Ꮳ is *tsa*, Nuosu ꀀ is *i* with a high tone.",
        "A table of signs.",
    ),
    "characters": (
        "Characters",
        "One sign for one word or word part, with little or no sound in it. Mandarin 行 is *xíng* (to go) or *háng* (row, firm).",
        "A lexicon, a search for word limits, and the sentence for signs with two readings.",
    ),
    "mixed": (
        "Mixed",
        "Word signs and sound signs side by side, as in Japanese (漢字 and かな), or a language that the package reads in two kinds of script, as Plains "
        "Cree in Latin letters and in syllabics.",
        "A dictionary for the word signs; one set of rules for each script.",
    ),
}
CONTEXT = [
    "The letter alone (or a fixed group of letters) decides.",
    "The neighbouring letters or a fixed place in the word decide: *c* before *e*, stress always on the first syllable.",
    "The whole word decides: stress by syllable weight or ending, vowel harmony, prefixes and suffixes, the dropped vowel of an abugida.",
    "The spelling does not decide. It takes a dictionary, or the sentence where a spelling has two readings.",
]
CONTEXT_WORK = [
    "Letter rules are complete.",
    "Letter rules with contexts are complete.",
    "Rules over the word, with lists of endings and exceptions.",
    "Rules give the letters and leave the rest out or guess it; a word list or a model is what helps.",
]
QUALIFIER = {"~": " (in part)", "=": " (by rule)", "?": " (not described)"}


def rules(c, memo={}):  # noqa: B006
    """Sections of a rule file with those of the files it includes."""
    if c not in memo:
        head, sec, out = {}, "", collections.defaultdict(list)
        for line in (RULES / f"{c}.rules").read_text(encoding="utf-8").splitlines():
            line = re.split(r"(?:^|\s)//", line)[0].strip()
            if m := re.fullmatch(r"\[(\w+)\]", line):
                sec = m[1]
            elif line and sec:
                out[sec].append(line)
            elif m := re.match(r"(\w+)\s*=\s*(.*)", line):
                head[m[1]] = m[2]
        base = head.get("include")
        if base and (RULES / f"{base}.rules").exists():
            h, o = rules(base)
            head = {**{k: v for k, v in h.items() if k == "reader"}, **head}
            for k, v in o.items():
                out[k] = out[k] + v
        memo[c] = head, out
    return memo[c]


def reads(c):
    """How a rule file reads: from its sections, so that the page follows the file."""
    head, sec = rules(c)
    if "spelling_of" in head:
        return f"rules into the spelling of `{head['spelling_of']}`"
    right = " ".join(x.split(">", 1)[1].split(" / ")[0] for s in ("text", "pre", "map", "post", "final") for x in sec[s] if ">" in x)
    stress = "ˈ" in right or any(x != "none" and not re.match(r"(mono|keep)\s*=", x) for x in sec["stress"])
    says = [w for w, on in (("stress", stress), ("tone", re.search("[˥˦˧˨˩]", right))) if on]
    out = "rules" + (" with " + " and ".join(says) if says else "")
    if "reader" in head or c in ("fa", "ur", "ps"):  # <code>.g2p, found by name
        out = "sentence model, " + out
    return out + ("; word list" if len(sec["words"]) >= 100 else "")


def builtin():
    names = re.search(r"pub const ALL: &\[Lang\] = &\[(.*?)\]", (ROOT / "src/lib.rs").read_text(encoding="utf-8"), re.S)[1]
    names = [x for x in re.findall(r"Lang::(\w+)", names) if x not in VARIETIES and not re.fullmatch(r"Ar[A-Z]\w+", x)]
    return [x.lower() for x in names]


def load():
    rows = [dict(zip(COLUMNS, r)) for r in csv.reader(DATA.open(encoding="utf-8"), delimiter="\t", quoting=csv.QUOTE_NONE)][1:]
    want = collections.Counter([p.stem for p in RULES.glob("*.rules")] + builtin())
    have = collections.Counter(r["code"] for r in rows)
    err = [f"no row: {' '.join(sorted(want - have))}"] if want - have else []
    err += [f"too many rows: {' '.join(sorted(have - want))}"] if have - want else []
    err += [f"{r['code']}: {r['kind']} {r['context']} {r['basis']}" for r in rows if r["kind"] not in KINDS or r["context"] not in list("0123")
            or r["basis"] not in ("source", "file", "estimate")]
    if err:
        sys.exit("docs/writing-systems.tsv: " + "; ".join(err))
    for r in rows:
        r["file"] = (RULES / f"{r['code']}.rules").exists()
        if r["file"]:
            h = header(RULES / f"{r['code']}.rules")
            r["name"], r["script"], r["reads"] = r["name"] or h.get("name", r["code"]), r["script"] or h.get("script", "Latn"), reads(r["code"])
    return rows


def features(r):
    return [x.strip() for x in r["hidden"].split(",") if x.strip() not in ("", "nothing", "not known")]


def shown(r):
    return ", ".join(x.rstrip("~=?") + QUALIFIER.get(x[-1], "") for x in features(r)) or r["hidden"]


def scores():
    out = {}
    for c, seen in looks().items():
        p = RULES / f"{c}.rules"
        if p.exists() and header(p).get("status", "measured") == "measured":
            out[c] = float(next(x for x in seen if x["sha"] == seen[-1]["sha"])["polyg2p"][0])
    for line in (ROOT / "README.md").read_text(encoding="utf-8").splitlines():
        cells = [x.strip(" *%") for x in line.split("|")]
        if len(cells) > 8 and (m := re.fullmatch(r"`([a-z]+)`", cells[2])) and re.fullmatch(r"[\d.]+", cells[5]):
            out[m[1]] = float(cells[5])
    return out


def page(rows):
    acc, n = scores(), collections.Counter(r["kind"] for r in rows)
    part = {k: sorted((r for r in rows if r["kind"] == k), key=lambda r: (r["name"], r["code"])) for k in KINDS}
    files = sum(r["file"] for r in rows)
    t = [
        "# Writing systems", "",
        f"What kind of writing each language of polyg2p has, what its spelling leaves out, and how much of the text a reading depends on: "
        f"{files} languages and scripts with a [rule file](languages.md) and {len(rows) - files} [built in](../README.md#languages) (Western Armenian counted on its own). "
        "The kind of writing says how a language has to be built; the last column says what is missing most.", "",
        "This page is generated by `uv run tools/writing_systems.py` from [writing-systems.tsv](writing-systems.tsv); do not edit it by hand.", "",
        "## The kinds of writing", "",
    ]
    t += [f"- **{h}** ({n[k]}). {text}" for k, (h, text, _) in KINDS.items()]
    t += [
        "", "The kind is that of the text polyg2p reads. Akkadian or Egyptian, which it reads in the Latin transcription of the scholars, count as "
        "alphabets.", "",
        "## How much context a reading needs", "", "| | What decides the sound | What that means for the rules | Languages |", "|---|---|---|---|",
    ]
    cx = collections.Counter(r["context"] for r in rows)
    t += [f"| {i} | {a} | {b} | {cx[str(i)]} |" for i, (a, b) in enumerate(zip(CONTEXT, CONTEXT_WORK))]
    toned = sum(r["context"] == "3" and {x for x in features(r) if x[-1] not in "~=?"} <= {"tone", "pitch accent", "stress"} for r in rows)
    t += [
        "", "A feature that only some texts leave out (accents, macrons, glottal stops) does not count: the number is for text that writes its marks. "
        "It is worked out from what the spelling hides and from the rules of the file; it is not a measurement. "
        f"A 3 does not mean that the output is mostly wrong: in {toned} of these languages the letters give every consonant and vowel, and only the tone, "
        "the accent or the stress is missing.", "",
        "## By kind", "",
        "The score is the median of the word accuracies measured on at least 50 words ([rule files](languages.md), test words; "
        "[built-in languages](../README.md#word-accuracy), all words). These scores mostly leave out stress and tone.", "",
        "| Kind | Languages | Most often not shown | Context 0 / 1 / 2 / 3 | Typical score | What works |", "|---|---|---|---|---|---|",
    ]
    for k, (h, _, works) in KINDS.items():
        f = collections.Counter(x.rstrip("~=?") for r in part[k] for x in features(r)).most_common(4)
        c = collections.Counter(r["context"] for r in part[k])
        s = [acc[r["code"]] for r in part[k] if r["code"] in acc]
        t.append(f"| {h} | {n[k]} | {', '.join(f'{a} ({b})' for a, b in f if b > 1 or n[k] < 5)} | {' / '.join(str(c[x]) for x in '0123')} | "
                 f"{f'{statistics.median(s):.1f}% ({len(s)})' if s else 'none'} | {works} |")
    t += [
        "", "## By what the spelling does not show", "",
        "*Always*: only a dictionary or the sentence knows it. *In part*: some texts or some words show it. *By rule*: the letters around it or its "
        "place in the word give it. *Not described*: no source says how it goes.", "",
        "| Not shown | Languages | Always | In part | By rule | Not described |", "|---|---|---|---|---|---|",
    ]
    q = collections.defaultdict(collections.Counter)
    for r in rows:
        for x in features(r):
            q[x.rstrip("~=?")][x[-1] if x[-1] in "~=?" else ""] += 1
    t += [f"| {a} | {sum(b.values())} | {b['']} | {b['~']} | {b['=']} | {b['?']} |" for a, b in sorted(q.items(), key=lambda x: (-sum(x[1].values()), x[0]))]
    est, own = (sum(r["basis"] == b for r in rows) for b in ("estimate", "file"))
    t += [
        "", "## Every language", "",
        "*Read by* is taken from the rule file: \"with stress\" and \"with tone\" say what the output has; tone that a text does not write is not added. "
        f"The hidden features come from a grammar, primer or article that was opened for the language ({len(rows) - est - own} rows) or from the rule file "
        f"and its notes ({own}). ¹ An estimate: no source says it ({est}).",
    ]
    for k, (h, _, _) in KINDS.items():
        t += ["", f"### {h} ({n[k]})", "", "| Language | Code | Script | Not shown by the spelling | Context | Read by | Largest gap |", "|---|---|---|---|---|---|---|"]
        t += [f"| {r['name']}{' ¹' if r['basis'] == 'estimate' else ''} | `{r['code']}` | {r['script'].replace('+', ', ')} | {shown(r)} | {r['context']} | {r['reads']} | "
              f"{'' if r['gap'] == '-' else r['gap']} |" for r in part[k]]
    return "\n".join(t) + "\n"


if __name__ == "__main__":
    data = load()
    text = page(data)
    if "--check" in sys.argv:
        sys.exit(0 if OUT.exists() and OUT.read_text(encoding="utf-8") == text else "docs/writing-systems.md is out of date: uv run tools/writing_systems.py")
    OUT.write_text(text, encoding="utf-8")
    print(collections.Counter(r["kind"] for r in data), collections.Counter(r["context"] for r in data), collections.Counter(r["basis"] for r in data))
