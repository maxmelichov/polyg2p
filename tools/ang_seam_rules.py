"""The seams of Old English compounds (data/rules/ang.rules), learned from the hyphens of the Bosworth-Toller headwords.

    uv run tools/ang_seam_rules.py bosworth_entries_export.csv data/rules/ang.rules

f þ s are voiceless and c g have their values of the word start where the second part of a compound begins (hús-hlǽfdige, hunig-smæc,
burh-geat). The dictionary writes the seam (36,500 of 62,800 headwords have a hyphen), texts do not. A rule is written for the
smallest window of letters that is a seam nearly everywhere in the headwords and their inflected forms. Source: see ang_length_rules.py.
"""
import collections, csv, re, sys, unicodedata

from ang_length_rules import ACC, forms

PREFIX = set("ge be bi for a on un in to of ofer under æt up ymb þurh wiþ forþ geond fore".split())
MIN_COUNT, MIN_SHARE = 3, 0.9
WINDOWS = [(l, r) for n in range(3, 8) for l, r in ((n - 2, 2), (n - 3, 3), (n - 4, 4)) if 1 <= l <= 4]
VOWEL = "aeiouyæ"
ENDING = re.compile("(um|an|as|as?t|od|ode?|on|un|ung?|ian?|en|es|er|e|a|u|o)#?")


def headwords(path):
    """(word without marks, positions of its seams)"""
    csv.field_size_limit(10**9)
    out = set()
    for r in csv.reader(open(path, encoding="utf8"), delimiter=";", quotechar='"'):
        w = unicodedata.normalize("NFC", r[1].strip().lower()).replace("ð", "þ") if len(r) > 1 else ""
        w = "".join(ACC.get(c, c) for c in w)
        if not re.fullmatch(r"[a-zæþ]+(-[a-zæþ]+)*", w):
            continue
        parts, i, seams = w.split("-"), 0, []
        for a, b in zip(parts, parts[1:]):
            i += len(a)
            if a not in PREFIX:
                seams.append(i)
        out.add((w.replace("-", ""), tuple(seams), "-" in w))
    return sorted(out)


def sound(left, c, right):
    """Left side and phones of the first letter of a second part; None where the rules read it so anyway."""
    if ENDING.fullmatch(right) or c == "c" and right[:1] == "h" or left in ("n", "s") or c == "c" and re.fullmatch("[^#]s", left):
        return None
    if c == "c" and right == "yr":  # two letters do not tell cyrran [tʃ] from cyrge [k]: the rules after the block do
        return None
    if c in "fþs":
        return (c, {"f": "fʰ", "þ": "θʰ", "s": "sʰ"}[c]) if right[:1] in tuple(VOWEL + "lmnrw") else None
    if c == "g":
        p = "j" if right[:1] in ("e", "i", "y") else "ɡ"
    else:
        p = "t͡ʃ" if right[:2] in ("ea", "eo", "ie") or right[:3] in ("yrc", "yrr", "yrd", "yrm") or right[:1] == "i" else "k"
    d = left[-1:] if left[-1:] == "n" or c == "c" and left[-1:] == "s" else ""
    return d + c, f"{d} {p}".strip()


def main():
    ex = []
    for w, seams, hyphen in headwords(sys.argv[1]):
        for f, weight in forms(w):
            if f[: len(w) - 2] != w[: len(w) - 2]:
                continue
            for i, c in enumerate(f):
                if c in "fþsgc" and 0 < i < len(f) - 1 and i <= len(w) - 2:
                    yes = i in seams
                    ex.append(("#" + f[:i], c, f[i + 1 :] + "#", yes, (weight if yes else 1) / (1 if hyphen else 2)))
    rules = []
    for nl, nr in WINDOWS:
        count = collections.defaultdict(lambda: [0.0, 0.0])
        for l, c, r, yes, weight in ex:
            if len(l) >= nl and len(r) >= nr:
                count[l[len(l) - nl :], c, r[:nr]][yes] += weight
        new = {k for k, (no, yes) in count.items() if yes >= MIN_COUNT and yes / (yes + no) >= MIN_SHARE}
        rules += sorted(new)
        ex = [e for e in ex if len(e[0]) < nl or (e[0][len(e[0]) - nl :], e[1], e[2][:nr]) not in new]
    lines = []
    for l, c, r in rules:
        x = sound(l, c, r)
        if x:
            lines.append(f"{x[0]} > {x[1]} / {l[:-1] if len(x[0]) > 1 else l}_{r}")
    lines = list(dict.fromkeys(lines))
    s = open(sys.argv[2], encoding="utf8").read()
    a, b = s.index("// seams: begin"), s.index("// seams: end")
    head = s[a:].split("\n", 1)[0]
    open(sys.argv[2], "w", encoding="utf8").write(s[:a] + head + "\n" + "\n".join(lines) + "\n" + s[b:])
    print(len(lines), "rules")


if __name__ == "__main__":
    main()
