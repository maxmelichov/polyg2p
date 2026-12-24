"""The [accents] section of data/rules/ceb.rules, from J. U. Wolff, A Dictionary of Cebuano Visayan (1972, public domain).

Every Cebuano word of the dictionary, headword or in an example, is written with its long vowel, glottal stops and irregular stress
(introduction, 3.0 to 3.2); this turns them into accents (á stress, final à glottal stop, â both, ʼ a glottal stop before a consonant)
and keeps the words that the rules, the prefixes and the shorter words of the list do not already read right.

usage: python3 tools/ceb_accents.py 40074.txt cmudict.dict        (rewrites the section; 40074.txt from https://www.gutenberg.org/ebooks/40074)
env: G2P_CLI (binary)
"""
import collections, os, re, subprocess, sys, tempfile, textwrap, unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CLI = os.environ.get("G2P_CLI", os.path.join(ROOT, "target", "release", "g2p"))
RULES = os.path.join(ROOT, "data", "rules", "ceb.rules")
ACUTE, GRAVE, WEDGE, MACRON = "\u0301", "\u0300", "\u030c", "\u0304"
MARKS = ACUTE + GRAVE + WEDGE + MACRON
WORD = rf"[a-zñ\u0303{MARKS}]+(?:-[a-zñ\u0303{MARKS}]+)*"
# words of the English text that are headwords as well
GLOSS = set("a an in is it if i us up as at by had has hand put man all but about animal him his hung mad may".split())
plain = lambda w: "".join(c for c in w if c not in MARKS)
nfc = lambda w: unicodedata.normalize("NFC", w)


def accents(w):
    """Wolff's notation (decomposed) as a word with accents."""
    seg = []
    for c in w:
        if c in MARKS:
            seg[-1][1] += c
        else:
            seg.append([c, ""])
    vowels = [i for i, (c, _) in enumerate(seg) if c in "aiu"]
    if not vowels:
        return None
    glottal = {i for i in vowels if GRAVE in seg[i][1]}
    marked = [i for i in vowels if set(seg[i][1]) & {ACUTE, WEDGE, MACRON}]
    if marked:
        stress = marked[-1]
    elif len(vowels) == 1:
        stress = None
    else:
        # 3.0: a closed penult has the stress, else the last syllable; ng is one consonant, ts and dy close the syllable
        pen, last = vowels[-2:]
        between = "".join(c for c, _ in seg[pen + 1:last])
        stress = pen if pen in glottal or "-" in between or len(between.replace("ng", "ŋ")) > 1 else last
    out = ""
    for i, (c, _) in enumerate(seg):
        if i in glottal and i == len(seg) - 1:
            out += c + ("\u0302" if i == stress else GRAVE)
        else:
            out += c + (ACUTE if i == stress else "") + ("ʼ" if i in glottal else "")
    return nfc(out)


def table(book, english):
    text = open(book, encoding="utf8").read()
    body = unicodedata.normalize("NFD", text[text.index("4.0 Listing of Entries"):text.index("*** END OF THE PROJECT GUTENBERG")])
    count, heads = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
    for par in re.split(r"\n\s*\n", body):
        par = par.strip()
        m = re.match(rf"({WORD}(?:, {WORD})*)(?:_\d+)?\s", par)
        for h in m[1].split(", ") if m else []:
            heads[plain(h)][h] += 1
        par = par.replace("-\n", "-").lower()
        for m in re.finditer(WORD, par):
            # not a part of a form such as nag-, -un
            if par[m.end():m.end() + 1] != "-" and par[max(m.start() - 1, 0):m.start()] != "-" and not re.search("[eoqxzfvcj]", plain(m[0])):
                count[plain(m[0])][m[0]] += 1
    tab = {}
    for b, c in count.items():
        c = dict(c)
        if b in english and b in c:
            # an English word of the glosses looks the same: it counts only for a headword without accents
            if b not in heads:
                del c[b]
            elif b not in heads[b] or b in GLOSS:
                c[b] = 0.5
        if len(b) > 1 and c:
            best = max(c, key=lambda w: (c[w] + 2 * heads.get(b, {}).get(w, 0), w))
            if accents(best):
                tab[b] = (accents(best), sum(c.values()))
    # one entry for a spelling with and without a hyphen: the one without, unless it is rare
    same = collections.defaultdict(list)
    for b in tab:
        same[b.replace("-", "")].append(b)
    return {k: tab[max(l, key=lambda b: (tab[b][1] * (1 if "-" in b else 3), b))][0] for k, l in same.items()}


def variants(k, e):
    """The word and its entry as they are, and with o and e for u and i: the stress rules look at the letters."""
    yield k, e
    for a, b in ("uo", "ie"):
        for v in {k.replace(a, b), re.sub(f"{a}(?=[^{a}]*$)", b, k)} - {k}:
            it = iter(v)
            yield v, nfc("".join(c if c in "\u0301\u0300\u0302ʼ-" else next(it) for c in unicodedata.normalize("NFD", e)))


def main():
    english = {l.split()[0].split("(")[0] for l in open(sys.argv[2], encoding="utf8")}
    tab = table(sys.argv[1], english)
    head, rest = re.split(r"^\[accents\]\n(?:.*\n)*?// end of accents\n\n", open(RULES, encoding="utf8").read(), maxsplit=1, flags=re.M)
    note = ("// J. U. Wolff, A Dictionary of Cebuano Visayan (1972, public domain), from headwords, derived forms and examples, by tools/ceb_accents.py;\n"
            "// á stress, final à glottal stop, â both, ʼ glottal stop before a consonant. i and u stand for e and o too.\n")

    def write(folder, words):
        body = "\n".join(textwrap.wrap(" ".join(words), 150, break_long_words=False, break_on_hyphens=False))
        with open(os.path.join(folder, "ceb.rules"), "w", encoding="utf8") as f:
            f.write(f"{head}[accents]\n{note}{body}\n// end of accents\n\n{rest}")

    with tempfile.TemporaryDirectory() as tmp:
        def read(words):
            env = dict(os.environ, POLYG2P_RULES=tmp)
            return subprocess.run([CLI, "ceb", "--words"], input="\n".join(words) + "\n", capture_output=True, text=True, env=env, check=True).stdout.split("\n")
        keep, by = [], collections.defaultdict(list)
        for k in tab:
            by[len(k)].append(k)
        # shorter words first: a longer one is needed only when prefix + shorter word is not right
        for n in sorted(by):
            write(tmp, keep)
            v = [(k, *x) for k in sorted(by[n]) for x in variants(k, tab[k])]
            got, want = read([w for _, w, _ in v]), read([e for *_, e in v])
            need = {k for (k, *_), a, b in zip(v, got, want) if a != b}
            keep += [tab[k] for k in sorted(need)]
    write(os.path.dirname(RULES), sorted(keep))
    print(len(tab), "words,", len(keep), "in the list")


if __name__ == "__main__":
    main()
