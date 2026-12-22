"""Danish lexicon from the NST pronunciation lexicon (Sprakbanken sbr-26, CC0) -> da.lex.

    uv run tools/da_build_lex.py NST.pron OUT_DIR [--held N]

NST.pron is `dan030224NST.pron` from https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-26/
(licence on that record: "CC Zero (public domain)"). It is Latin-1, `;`-separated; field 0 is the spelling,
1 the part of speech, 7 a GARB flag, 9 ABBR/ACR, 10 an expansion, 11 the SAMPA transcription (`"` primary and `%` secondary
stress at the start of a syllable, `$` syllable boundary, `?` stød after its carrier, `:` length).

Output (OUT_DIR): da_lex.tsv (word<TAB>IPA, lower case keys) and, if target/release holds the tools, da.l2s (letter-to-sound
trees trained on it, src/l2s.rs) and da.lex (the words the trees misread, so every NST word keeps its reading).
With --held N, words with md5("da-held|" + word) % N == 0 go to da_held.tsv instead and are left out of the
lexicon: that split scores the letter rules on words the lexicon never saw.

Entry choice: abbreviations, acronyms, rows with an expansion, GARB rows and multi-word rows are skipped; a lower-case spelling wins over
a capitalised one (name); a closed-class reading (preposition, article, pronoun, conjunction) wins over the
others, so `i`, `en`, `af`, `man` get their function-word form rather than the noun/numeral one; among the
remaining rows the most frequent transcription wins, ties go by part of speech, then to the capitalised rows.

Notation (the one sv.rs and de.rs use): stress mark right before the syllable's vowel, length `ː`, stød `ˀ`
right after its carrier. SAMPA `6` is ʌ as the nucleus of a stressed syllable (godt, høj, over), the
non-syllabic ɐ̯ after a vowel (bord boɐ̯ˀ, mor), and ɐ otherwise (søster). `s'` is ɕ; b d g are the unaspirated
stops, p t k the aspirated ones (written plain, as in the WikiPron broad convention).
"""
import argparse, collections, hashlib, os, re, subprocess, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
TOK = re.compile(r"s'|[aeEAiyuoOQ29]:|[aeEAiyuoOQ29@6]|[bdgptkfvsSmnNlhjwDRrC]|tS|\?|\"|%|\$")
V = {"a": "a", "A": "ɑ", "e": "e", "E": "ɛ", "i": "i", "y": "y", "u": "u", "o": "o", "O": "ɔ", "Q": "ɒ",
     "2": "ø", "9": "œ", "@": "ə"}
C = {"b": "b", "d": "d", "g": "ɡ", "p": "p", "t": "t", "k": "k", "f": "f", "v": "v", "s": "s", "S": "ʃ",
     "s'": "ɕ", "m": "m", "n": "n", "N": "ŋ", "l": "l", "h": "h", "j": "j", "w": "w", "D": "ð", "R": "ʁ",
     "r": "ʁ", "C": "ç", "tS": "ʧ"}
CLOSED = ("PP", "DT", "PN", "KN")
POS_RANK = {p: i for i, p in enumerate(["PP", "DT", "PN", "KN", "AB", "VB", "JJ", "NN", "RG"])}


def is_vowel(t):
    return t.rstrip(":") in V or t in ("@", "6")


def convert(sampa):
    """One NST transcription -> IPA, or None if it holds something this converter does not know."""
    s = sampa.replace("¤", "")
    if "_" in s or not s:
        return None
    out = []
    for syl in s.split("$"):
        toks = TOK.findall(syl)
        if "".join(toks) != syl:
            return None
        mark = ""
        while toks and toks[0] in ('"', "%"):
            mark = "ˈ" if toks[0] == '"' or mark == "ˈ" else "ˌ"
            toks = toks[1:]
        if any(t in ('"', "%") for t in toks):
            return None
        ph = []
        nucleus = False
        for t in toks:
            if t == "?":
                if not ph:
                    return None
                ph.append("ˀ")
                continue
            if is_vowel(t):
                if t == "6":
                    if nucleus:
                        p = "ɐ̯"
                    else:
                        p = "ʌ" if mark else "ɐ"
                else:
                    p = V[t.rstrip(":")] + ("ː" if t.endswith(":") else "")
                if not nucleus and mark:
                    ph.append(mark)
                nucleus = True
                ph.append(p)
            else:
                ph.append(C[t])
        if mark and not nucleus:
            ph.insert(0, mark)
        out.append("".join(ph))
    return "".join(out)


def read_nst(path):
    """word -> list of (is_lower_spelling, pos, transcription)"""
    rows = collections.defaultdict(list)
    for line in open(path, encoding="latin-1"):
        f = line.rstrip("\n").split(";")
        if len(f) < 12 or not f[11]:
            continue
        orth = f[0]
        if f[7] == "GARB" or f[9] in ("ABBR", "ACR"):
            continue
        # field 10 holds the expansion of an abbreviation or a source note even on rows not flagged in field 9
        # (hm hektometer, pt platin, v verbum): such a row is read as its expansion, so it is left out
        if f[10] and f[10].replace("_", " ").lower() != orth.lower():
            continue
        if not orth.isalpha():
            continue
        # field 3 joins the words of a multi-word expression with _ (Buenos_Aires, New_Zealand, de_facto): field 11
        # is then the reading of the whole phrase, stored under each of its words, so the phrase would be read twice
        if "_" in f[3]:
            continue
        # a single letter is its letter name or a function word, not a name (j: a surname row, ˈʌjsdɑjn)
        if len(orth) == 1 and f[1].startswith("PM"):
            continue
        # Roman numerals are numbers, not words: XI elleve, XV femten, and II, VII and XII carry two values each
        if f[1] == "RG" and orth.isupper() and set(orth) <= set("IVXLCDM"):
            continue
        # a short token whose reading has more syllables than it has letters is a different word's reading, an
        # abbreviation not flagged in fields 9 or 10: if ifølge, evt eventuelt, hg hektogram, kgm, co kompagni
        if 2 <= len(orth) <= 3 and f[11].count("$") + 1 > len(orth):
            continue
        rows[orth.lower()].append((orth == orth.lower(), f[1], f[11]))
    return rows


def choose(cands):
    every = collections.Counter(c[2] for c in cands)
    low = [c for c in cands if c[0]]
    cands = low or cands
    # a closed-class reading (preposition, article, pronoun, conjunction) is the one running text needs:
    # man (pronoun) over man (mane), i over the letter name
    closed = [c for c in cands if c[1] in CLOSED]
    if closed:
        best = min(POS_RANK[c[1]] for c in closed)
        cands = [c for c in closed if POS_RANK[c[1]] == best]
    n = collections.Counter(c[2] for c in cands)
    rank = {}
    for _, pos, t in cands:
        rank[t] = min(rank.get(t, 99), POS_RANK.get(pos, 50))
    # a tie goes to the function-word reading, then to the capitalised rows (sol: the name Sol says so:?l)
    return max(n, key=lambda t: (n[t], -rank[t], every[t]))


def held(w, n):
    return n > 0 and int(hashlib.md5(("da-held|" + w).encode()).hexdigest(), 16) % n == 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("nst")
    ap.add_argument("out")
    ap.add_argument("--held", type=int, default=0)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    rows = read_nst(a.nst)
    lex, bad = {}, 0
    for w, cands in rows.items():
        ipa = convert(choose(cands))
        if ipa is None:
            bad += 1
            continue
        lex[w] = ipa
    tsv = os.path.join(a.out, "da_lex.tsv")
    nh = 0
    with open(tsv, "w", encoding="utf8") as o, open(os.path.join(a.out, "da_held.tsv"), "w", encoding="utf8") as h:
        for w in sorted(lex):
            if held(w, a.held):
                h.write(f"{w}\t{lex[w]}\n")
                nh += 1
            else:
                o.write(f"{w}\t{lex[w]}\n")
    print(f"{len(lex)} words ({bad} skipped: unknown symbols), {nh} held out", file=sys.stderr)
    bins = os.path.join(ROOT, "target", "release")
    if os.path.exists(os.path.join(bins, "train_l2s")):
        f = lambda x: os.path.join(a.out, x)
        # the trees learn the words of one primary stress; da.lex lists the others and what the trees misread
        with open(f("da_train.tsv"), "w", encoding="utf8") as o, open(f("da_rest.tsv"), "w", encoding="utf8") as r:
            for l in open(tsv, encoding="utf8"):
                w, p = l.rstrip("\n").split("\t")
                (o if p.count("ˈ") == 1 and w.isalpha() else r).write(l)
        subprocess.run([os.path.join(bins, "train_l2s"), f("da_train.tsv"), f("da.l2s"), "--trees", "5", "--gain", "6", "--bag", "100", "--feat", "40",
                        "--vowels", "aeiouyæøåéèüöä", "--exceptions", f("da_exc.tsv"), "--test", f("da_held.tsv")], check=True)
        with open(f("da_list.tsv"), "w", encoding="utf8") as o:
            # single letters are looked up before the trees read them, words without a vowel letter (tv) are not given to
            # the trees, rare letters are outside their alphabet
            own = {l for l in open(tsv, encoding="utf8") if re.match("(.\\t|[^\\t]*[^a-zæøåéèüöä\\t]|[^aeiouyæøåéüöä\\t]*\\t)", l.split("\\t")[0] + "\\t")}
            o.writelines(sorted(own | set(open(f("da_exc.tsv"), encoding="utf8")) | set(open(f("da_rest.tsv"), encoding="utf8"))))
        subprocess.run([os.path.join(bins, "build_lex"), f("da_list.tsv"), f("da.lex")], check=True)


if __name__ == "__main__":
    main()
