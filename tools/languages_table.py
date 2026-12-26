"""Write docs/languages.md: every language read by a rule file, with its status and logged test score.

Names and status come from data/rules/*.rules, scores from tests/locked/LOOKS.tsv (each language's test words, sha256 % 5 = 0), the
comparison with espeak-ng from docs/espeak_folded.tsv (tools/compare_espeak.py).
Usage: uv run tools/languages_table.py [--check]"""
import collections
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "docs/languages.md"
# development scores of 2026-12-22 (tk, bo 2026-12-23): code, score, score without the feature, why
LIMITS = [
    ("tk", "70.6", "94.2", "The spelling does not write vowel length. No open word list with Turkmen length was found."),
    ("osx", "81.0", "92.8", "The manuscripts do not write vowel length."),
    ("ur", "24.6", "66.1", "Short vowels are not written; the rule file is scored alone here. With the lexicon and the model of the package it is 71.2%."),
    ("bo", "50.5", "71.9", "No aspiration is written in a second syllable, after the textbooks; the reference mostly has it. Tones: the reference leaves the tone of the last syllable out in many words, and the script does not show where a word ends."),
    ("nn", "61.0", "75.5", "Vowel length and silent d are only partly shown; the reference mixes dialects and transcribers."),
    ("enm", "58.0", "67.6", "Vowel length is not shown, nor whether a final e was spoken."),
    ("skr", "57.7", "", "Short vowels are not written, and there is no reading model as for Urdu."),
    ("snd", "58.5", "", "Short vowels are not written; most errors are ə for ɪ or ʊ."),
    ("mnw", "59.7", "", "The reference mixes transcribers and dialects; many words have two or more forms."),
    ("sco", "69.5", "", "Scots has no standard spelling and the dialects differ."),
    ("cor", "67.9", "", "The reference mixes the middle and the late variety without labels."),
    ("li", "59.5", "66.5", "Much of the reference is in a private spelling (s for z, uu for uː); the file follows the standard one."),
    ("fo", "64.1", "70.9", "Faroese has no spoken standard and the reference is small and mixed; most errors are in vowel length and in glides."),
    ("ga", "68.4", "", "The reference mixes three dialects without labels, and 55% of the words have a transcription from one of them only."),
    ("gd", "59.4", "", "The reference gives most words in one dialect only (ə or a in -an, iə or ia, ɔ or ɤ in oi)."),
    ("nap", "72.1", "", "Open and closed e and o are not written; the final vowel is ə in the file and partly full in the reference."),
    ("fro", "72.1", "", "Open and closed e and o are not written, nor whether u is y, o or u."),
    ("arc", "68.7", "", "The reference mixes academic, Sephardi and Ashkenazi readings."),
    ("kk-latn", "54.5", "", "As the Cyrillic file on the same words (55.0%): the errors are in the vowels."),
    ("kk-arab", "52.8", "", "As the Cyrillic file on the same words (56.2%)."),
]
ESPEAK = ROOT / "docs/espeak_folded.tsv"


def header(p):
    s = p.read_text(encoding="utf-8")
    s = s[: s.find("\n[")] if "\n[" in s else s
    return {m[1]: m[2].split("//")[0].strip() for m in re.finditer(r"^(\w+)[ \t]*=[ \t]*(.*)$", s, re.M)}


def looks():
    out = collections.defaultdict(list)
    for line in (ROOT / "tests/locked/LOOKS.tsv").read_text(encoding="utf-8").splitlines():
        m = re.search(r"rule file ([a-z0-9-]+):? (.*)", line)
        if not m or "part of the row above" in line:  # a score on some of the words of another row
            continue
        g = {"gold": line.split("\t")[1].split(" words ")[0], "sha": line.split("\t")[2]}
        for kind in ("broad", "lang"):  # the notation-folded score replaces the broad one
            k = re.search(rf"polyg2p {kind}(?: \S+)? acc ([\d.]+)% PER ([\d.]+)%", m[2])
            if k:
                g["polyg2p"] = (k[1], k[2])
        n = re.search(r"\(n (\d+)", m[2])
        g["n"] = n[1] if n else ""
        if "polyg2p" in g:
            out[m[1]].append(g)
    return out


def main():
    rows, seen = {"measured": [], "indicative": [], "unmeasured": []}, looks()
    for p in sorted((ROOT / "data/rules").glob("*.rules")):
        c, h = p.stem, header(p)
        st = h.get("status", "measured")
        page = f"[{c}](results/{c}.md)" if (ROOT / f"docs/results/{c}.md").exists() else ""
        g = next(x for x in seen[c] if x["sha"] == seen[c][-1]["sha"]) if seen.get(c) else {}  # first look at the latest word list
        acc, per = g.get("polyg2p", ("", ""))
        twice = " ²" if len(seen.get(c, [])) > 1 else ""
        rows[st].append((h.get("name", c), c, g.get("n", ""), acc and f"{acc}%{twice}", per and f"{per}%", page))
    n = {k: len(v) for k, v in rows.items()}
    t = [
        "# Languages read by rule files",
        "",
        f"{sum(n.values())} languages and scripts are plain-text rule files in `data/rules/` ([format](rule-files.md)). The languages with "
        "their own Rust module are on [their own page](built-in-languages.md).",
        "",
        "This page is generated by `uv run tools/languages_table.py`; do not edit it by hand.",
        "",
        "The score is word accuracy on the words with sha256 % 5 = 0, which were kept apart while the rules were written and scored once. "
        "The reference is Wiktionary, mostly from WikiPron; where it is another list, the page of the language names it. Notation differences are "
        "folded by `tools/collapse_<code>.py` where it exists. All words count the same. No number means that the list was too small "
        "to keep words apart; the page then says how many words were compared. How espeak-ng does is in [a table of its own](#against-espeak-ng).",
        "",
        "² Scored more than once (the same words again after a change, or another word list): the first score on the latest list. Every score is in tests/locked/LOOKS.tsv.",
    ]
    text = {
        "measured": "At least 50 test words.",
        "indicative": "Fewer than 50 test words, or a reference that mixes dialects, was itself made from the spelling (NorthEuraLex) or is not "
        "independent of the rules. Treat the number as a hint.",
        "unmeasured": "No usable transcriptions were found, or fewer than ten words. The rules follow the sources named at the top of each file, and nobody "
        "has checked the output. The page of each language says what was searched.",
    }
    for st, rs in rows.items():
        t += ["", f"## {st.capitalize()} ({n[st]})", "", text[st], ""]
        if st == "unmeasured":
            t += ["| Language | Code | Notes |", "|---|---|---|"] + [f"| {r[0]} | `{r[1]}` | {r[5]} |" for r in sorted(rs)]
        else:
            t += ["| Language | Code | Test words | polyg2p | Phone errors | Notes |", "|---|---|---|---|---|---|"]
            t += [f"| {r[0]} | `{r[1]}` | {r[2]} | {r[3]} | {r[4]} | {r[5]} |" for r in sorted(rs)]
    names = {r[1]: r[0] for rs in rows.values() for r in rs}
    t += [
        "", "## The weakest files", "",
        "Files under 70% with at least 50 test words, and what holds them back. Development words, notation folded; the last column leaves out, on "
        "both sides, the feature that the spelling does not show (`tools/eval_rules.py CODE --blind RE`).", "",
        "| Language | Code | Score | Without the feature | What is missing |", "|---|---|---|---|---|",
    ]
    t += [f"| {names[c]} | `{c}` | {a}% | {b and b + '%'} | {why} |" for c, a, b, why in LIMITS]
    t += [
        "", "## Against espeak-ng", "",
        "The scores above fold what polyg2p's notation and the reference write differently, language by language. For espeak-ng, which has conventions "
        "of its own, such a score measures notation: 1.9% for Icelandic, 40% for Maori. So the two are compared by one coarse fold that is the same for "
        "every language and both systems ([tools/wide_fold.py](../tools/wide_fold.py): no stress, length, tone or diacritics, one letter for "
        "neighbouring vowels, one r, one l, and so on). It says how often the same sounds are read, not how finely, and it hides "
        "real mistakes of both. The words are the development words, on which the rules were written, so polyg2p's figures are high; "
        "written by `tools/compare_espeak.py`. Faroese, Konkani and Cherokee are missing because espeak-ng 1.52 has a voice "
        "but reads letter names or nothing.", "",
        "| Language | Code | Words | polyg2p | espeak-ng | Phone errors, polyg2p | Phone errors, espeak-ng |", "|---|---|---|---|---|---|---|",
    ]
    for line in ESPEAK.read_text(encoding="utf-8").splitlines()[1:]:
        c, _, k, _, _, a, b, x, y = line.split("\t")
        a, b = (f"**{v}%**" if float(v) > float(w) else f"{v}%" for v, w in ((a, b), (b, a)))
        t.append(f"| {names[c]} | `{c}` | {k} | {a} | {b} | {x}% | {y}% |")
    s = "\n".join(t) + "\n"
    if "--check" in sys.argv:
        sys.exit(0 if OUT.exists() and OUT.read_text(encoding="utf-8") == s else "docs/languages.md is out of date: uv run tools/languages_table.py")
    OUT.write_text(s, encoding="utf-8")
    print(n)


if __name__ == "__main__":
    main()
