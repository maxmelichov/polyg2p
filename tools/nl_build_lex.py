#!/usr/bin/env python3
"""nl-int.lex: Dutch words with the main stress (and some vowels) of the Instituut voor de Nederlandse Taal.

Source: data/nl.txt of ipa-dict (https://github.com/open-dict-data/ipa-dict), provided by the Instituut voor de Nederlandse Taal under a CC BY
licence. The sounds are those of the rules (src/nl.rs); from the list come the place of the main stress, and the vowel where the spelling hides it
and the list is the better source (VOWELS). English Wiktionary's marks were used to choose what to take, not as a source of any reading.

usage: nl_build_lex.py nl.txt G2P_BINARY OUT.tsv [--differ]     (then: build_lex OUT.tsv nl-int.lex; the binary runs without nl-int.lex)
"""
import collections, os, re, subprocess, sys, tempfile

NUCLEUS = re.compile(r"ɛi|ɛɪ|œy|œʏ|ʌu|ʌʊ|ɑu|ɔu|[aeiouyøɑɛɪɔʏœəɐʉɵ]ː?")
SAME = {"ʉ": "ʏ", "ɵ": "ʏ", "a": "aː", "e": "eː", "o": "oː", "ø": "øː", "iː": "i", "uː": "u", "yː": "y", "ɔu": "ʌu", "ʌʊ": "ʌu", "ɑu": "ʌu", "ɛɪ": "ɛi", "œʏ": "œy"}
# (vowel of the rules, vowel of the list) that the list has right much more often
VOWELS = {("eː", "ə"), ("ə", "ɛ"), ("ɛ", "ə"), ("ə", "eː"), ("ɪ", "i"), ("oː", "ɔ"), ("ɔ", "oː"), ("ɑ", "aː"), ("ɑ", "ɛ"), ("i", "ɪ"), ("eː", "ɛ"),
          ("øː", "œy"), ("ɛ", "eː"), ("aː", "eː"), ("i", "ə"), ("oː", "u"), ("eː", "i")}
# both stresses are usual in daarom, hiermee, waarvoor
KEEP = re.compile(r"^(daar|hier|waar|er)(aan|achter|af|bij|binnen|boven|door|heen|in|langs|mee|na|naar|naast|om|omheen|onder|op|over|tegen|toe|tussen|uit|van|vandaan|voor)$")

FAR = 0.35  # from this share of different sounds on, the whole reading of the list is taken


# where the list is no better source after all, by the development words of WikiPron
LEARNED = re.compile(r"^(re|pre|cre)(?!geer|ger|sent$).*(tie|ties|sie|sies|ant|antie|ent|enten?|[^g]eren|iek|ieus|ieuze|ist|iste|isten|es)$|^(fe|he)(?=der|l+en).*(tie|ties|is\w*)$|erieur|eriorit|^atlet|^defect")


def refused(w, x, y, last):
    """redactie, relevant, superieur keep a full e, persoon and arrest ɛ, ome, rape and mythe a schwa, plan is not English (planbureau)"""
    return ((x, y) == ("eː", "ə") and len(w) < 14 and LEARNED.search(w) or (x, y) == ("ɛ", "ə") and re.search("persoo?n|^arrest", w)
            or (x, y) == ("ə", "eː") and last and (w in ("ome", "rape", "synecdoche") or w.endswith("mythe")) or (x, y) == ("ɑ", "ɛ") and re.match("plan(?!n)", w))


def vowels(p):
    return [SAME.get(m, m) for m in NUCLEUS.findall(re.sub("[ˈˌ.]", "", p))]


def stress(p):
    """index of the stressed vowel"""
    i = p.find("ˈ")
    return None if i < 0 else len(NUCLEUS.findall(p[:i]))


def convert(w, p):
    """a reading of the list in the signs of the rules"""
    p = p.replace("͡", "").replace("̯", "")
    p = re.sub("ˈ([^aeiouyøɑɛɪɔʏœəɐʉɒæ]*)", r"\1ˈ", p).replace("ˌ", "").replace(".", "")
    for a, b in (("ɑu", "ʌʊ"), ("ɛi", "ɛɪ"), ("œʏ", "œy"), ("iː", "i"), ("uː", "u"), ("yː", "y"), ("ʉ", "ɵ"), ("ɒː", "ɔː"), ("ɒ", "ɔ"), ("tʃ", "ʧ"), ("dʒ", "ʤ"), ("g", "ɡ")):
        p = p.replace(a, b)
    p = re.sub("(?<=[aeiouyøɑɛɪɔʏœəɵʊː])ʋ(?![aeiouyøɑɛɪɔʏœəɵˈr])", "w", p).replace("ʌʊw", "ʌʊ")
    p = re.sub("(?<=oː)j(?![aeiouyøɑɛɪɔʏœəɵˈ])", "i", p)
    if w.startswith("g") and p.lstrip("ˈ").startswith("x"):
        p = p.replace("x", "ɣ", 1)
    return p + "n" if w.endswith("en") and p.endswith("ə") else p


def far(a, b):
    """how many sounds differ, as a share of the longer one"""
    f = lambda p: re.sub("[ˈˌː]", "", p)
    a, b = f(a), f(b)
    row = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        last, row[0] = row[0], i
        for j, y in enumerate(b, 1):
            last, row[j] = row[j], min(row[j] + 1, row[j - 1] + 1, last + (x != y))
    return row[-1] / max(len(a), len(b), 1)


def merge(ours, theirs, w=""):
    """our reading with their stress and vowels"""
    if "." in theirs or "ˈ" in theirs:
        a, b = vowels(ours), vowels(theirs)
        k = stress(theirs)
        if k is None or k >= len(b) or len(a) < 2:
            return ours
        plain = ours.replace("ˌ", "").replace("ˈ", "")
        at = list(NUCLEUS.finditer(plain))
        new = [m.group() for m in at]
        if len(a) == len(b):
            for i, (x, y) in enumerate(zip(a, b)):
                if (x, y) in VOWELS and not refused(w, x, y, i == len(a) - 1) and not (y == "ə" and i == k):
                    new[i] = y
        else:  # one of them counts a glide as a vowel: the same vowel at the same distance from the end, or from the beginning
            e = len(b) - k
            if e <= len(a) and a[-e] == b[k]:
                k = len(a) - e
            elif k >= len(a) or a[k] != b[k]:
                return None
        if new[k] == "ə":
            return ours
        same = k == stress(ours)
        if same and new == [m.group() for m in at]:
            return ours
        out, pos = [], 0
        marks = [] if not same else [len(NUCLEUS.findall(ours[:m.start()])) for m in re.finditer("ˌ", ours)]
        for i, m in enumerate(at):
            out += [plain[pos:m.start()], "ˈ" if i == k else "ˌ" if i in marks and new[i] != "ə" else "", new[i]]
            pos = m.end()
        return "".join(out) + plain[pos:]
    return ours


def inflected(w):
    """the forms of a word that the list may lack: criminelen criminele (crimineel), objecten (object), uitgevers (uitgever), metingen (meting)"""
    out = {w + "s": "s"} if re.search("(er|el|en|em|aar|eur|or|ie|ist|ent|a|o|é)$", w) else {}
    v = {"f": "v", "s": "z"}
    m = re.fullmatch("(.*[^aeiou])([aeou])\\2([bdfgklmnprst])", w)
    if m:
        a, x, c = m.groups()
        for c in {c, v.get(c, c)}:
            out.update({a + x + c + "en": "ən", a + x + c + "e": "ə"})
    elif re.search("(ie|eu|oe|ui|ij|ei|ou|au)[bdfgklmnprst]$|[^aeiou][bcdfgklmnprstx]$|ing$|isch$", w):
        for b in {w, w[:-1] + v.get(w[-1], w[-1])}:
            out.update({b + "en": "ən", b + "e": "ə"})
    elif re.search("[^aeiou][aeiou][bdfgklmnprst]$", w):
        out.update({w + w[-1] + "en": "ən", w + w[-1] + "e": "ə"})
    if w.endswith("heid"):
        out = {w[:-2] + "den": None}
    return out


def main():
    lines = collections.OrderedDict()
    rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="utf8")]
    for w, p in sorted(rows, key=lambda r: not r[0].islower()):  # rus before Rus
        if w.isalpha() and len(w) > 1 and not w.isupper() and (w.islower() or w.lower() not in lines):
            lines.setdefault(w.lower(), []).extend(x.strip(" /") for x in p.split(","))
    words = sorted(lines)
    env = {**os.environ, "POLYG2P_DATA": tempfile.mkdtemp()}  # no nl-int.lex there
    read = lambda ws: subprocess.run([sys.argv[2], "nl"], input="\n".join(ws) + "\n", capture_output=True, text=True, env=env).stdout.split("\n")
    ours = read(words)
    forms = {}
    base = {}
    for w, p in zip(words, ours):
        if p and " " not in p:
            for f, e in inflected(w).items():
                if e and f not in lines:
                    forms.setdefault(f, (w, e))
    n = 0
    with open(sys.argv[3], "w", encoding="utf8") as f:
        for w, p in zip(words, ours):
            if not p or " " in p:
                continue
            marked = [x for x in lines[w] if "ˈ" in x]
            # two readings (voorkomen): the one the rules have, when they have one of them
            new = p if KEEP.search(w) or not marked or stress(p) in [stress(x) for x in marked if len(vowels(x)) == len(vowels(p))][1:] else merge(p, marked[0], w)
            if new is None or marked and len(w) > 3 and far(new, convert(w, marked[0])) >= FAR:
                new = convert(w, marked[0])  # a loan the rules do not know (management, oeuvre)
            base[w] = new
            n += new != p
            if new != p or "--differ" not in sys.argv:
                print(w, new, sep="\t", file=f)
        # the stress and the vowels of the word in its forms
        keys = sorted(forms)
        m = 0
        for f_, p in zip(keys, read(keys)):
            w, e = forms[f_]
            new = p and " " not in p and w in base and "ˈ" in base[w] and len(vowels(p)) == len(vowels(base[w] + e)) and merge(p, (re.sub("i(s)$", r"ɪ\1", base[w]) if f_ == w + "sen" else base[w]) + e, f_)
            if new and stress(new) != stress(p):
                print(f_, new, sep="\t", file=f)
                m += 1
    print(len(words), "words,", n, "changed,", m, "forms", file=sys.stderr)


if __name__ == "__main__":
    main()
