"""Convert the NST Swedish pronunciation lexicon (Språkbanken at the National Library of Norway, CC0 1.0) to the
espeak-style notation of src/sv.rs, for the lexicon `sv-nst.lex` that ships with the package.

Source: https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-22/ ("NST Pronunciation Lexicon for
Swedish", licence field: "CC Zero (public domain)"), file sv.leksikon.tar.gz -> swe030224NST.pron (Latin-1,
`;`-separated; field 1 the word, field 2 the part of speech, field 4 the compound members split by `+`, field 10
ABBR/ACR, field 12 the transcription in NST SAMPA).

usage: sv_nst_lex.py swe030224NST.pron out.tsv && target/release/build_lex out.tsv data-out/sv-nst.lex
       sv_nst_lex.py --report swe030224NST.pron     (what is left out, repaired or re-chosen, by reason)

Notation (NST SAMPA -> src/sv.rs):
* `"` / `""` (accent I / II) mark the syllable with the primary stress -> `ˈ` before its vowel; `%` -> `ˌ`.
  Tone accents are not marked, as everywhere in sv.rs.
* the diphthongs `a*U E*U` -> `aʊ ɛɵ` (paus `pˈaʊs`, Europa `ɛɵrˈuːpa`), as the rules of src/sv.rs have them.
* vowels: `i: I y: Y e: E: E 2: 9 9: u: U o: O A: a } u0` -> `iː ɪ yː y eː ɛː ɛ øː œ øː uː ʊ oː ɔ ɑː a ʉ ɵ`. NST has no
  schwa; its short `e` is written the way the rules of sv.rs write an e: `ɛ` in a stressed syllable and before the
  primary stress (eftersom `ɛftɛʂˈɔm`, president `prɛsɪdˈɛnt`), `ə` after it and in the unstressed prefix be-
  (betala `bətˈɑːla`). In a compound whose members NST field 4 gives, the stress is the one of the e's own member,
  so each member keeps its standalone vowels (abiturientexamen `...ɛksˌɑːmən`, as examen `ɛksˈɑːmən`). `ʉ` is written bare (sv.rs `long_u` decides its length).
* `s'` -> `ɕ`, `x\\` -> `sx` (the sj-sound as sv.rs writes it), `N` -> `ŋ`, `g` -> `ɡ`.
* retroflexes (consonant + `` ` ``): NST writes them without the `r` they come from (`o:d`n`IN` ordning). A run that
  an `r` (+ d t n l s) of the spelling accounts for is written `r` + dental (`rd rt rn rl`), or `ʂ` for `s``; the rest
  of the run is plain dentals, so sv.rs turns them into `ɖɳ ʈ ...` with its own retroflex and spreading rules
  (ordning -> `oːɖɳɪŋ`). A run right after a written `r` takes no second one (Arlanda `A:r$l`and` `ɑːrlanda`,
  marsch `mars`` `maʂ`: r + `s`` is `ʂ` alone). A run
  that no `r` accounts for is the sh-sound of the spelling (bransch `bran`s``, match, lunch, page, kanske): its `s``
  is `ʃ` and its other consonants are plain (bransch `branʃ`, page `pɑːʃ`).
* NST repeats a consonant across a syllable boundary (handlande `hand$land$de`): two equal consonants in a row are
  one, unless the spelling doubles that letter.

Proper names (part of speech PM) are taken where no other word has the spelling (Jack is read as jack
is), with a capital, so that src/sv.rs makes no compounds of them.
Left out: acronyms (ACR), abbreviations (ABBR, and the untagged ones, read longer
than they are spelled: rows without a part of speech, words without a vowel letter, and words of up to five letters
read two or more sounds longer: mag `majɪstər`, utb, tis, kl, lörd, hr), entries marked GARB or not SWE,
other capitalised spellings, multi-word entries, words with digits, hyphens or other non-letters, and transcriptions
with symbols outside the table.

NST source errors, found by aligning each spelling with its transcription (`mismatches`: a consonant letter with no
sound, a consonant sound with no letter) and checking the flagged entries against the rules of sv.rs:
* a word listed more than once keeps the transcription with the fewest mismatches (ties keep the first:
  ignorans `I$gnU$nU$"rans` / `I$gnU$"rans`, ockuperad `O$k}:$"e:$rad` / `O$k}:$"pe:$rad`);
* four families that drop a consonant of their stem are repaired (REPAIRS): industri- without the d
  (`In$}:$"stri:`), konsulent/konsument compounds without the s, ockup- without the p, kooperation without the r;
* any other entry in which a consonant letter that begins a syllable has no sound is left out (påpälsade
  `pˈoːpˌɛlsaə`, iskruvning `ˈiːskˌʉvnɪŋ`, omgärdade `ˈɔmˌɛːrdadə`); sv.rs rebuilds it from its stem and ending or
  from its compound parts. Silent h w j and the g of -gn- are not errors (whiskey, steward, designera).
"""
import itertools, re, sys, unicodedata

VOWELS = [("a*U", "aʊ"), ("E*U", "ɛɵ"), ("u0", "ɵ"), ("i:", "iː"), ("y:", "yː"), ("e:", "eː"), ("E:", "ɛː"), ("2:", "øː"), ("9:", "øː"), ("u:", "uː"),
          ("o:", "oː"), ("A:", "ɑː"), ("}:", "ʉ"), ("a:", "ɑː"), ("I", "ɪ"), ("Y", "y"), ("E", "ɛ"), ("2", "œ"), ("9", "œ"),
          ("U", "ʊ"), ("O", "ɔ"), ("a", "a"), ("}", "ʉ"), ("i", "ɪ"), ("y", "y"), ("u", "ʊ"), ("o", "ɔ"), ("A", "a"), ("e", "e")]
CONS = [("x\\", "sx"), ("s'", "ɕ"), ("N", "ŋ"), ("g", "ɡ"), ("b", "b"), ("d", "d"), ("f", "f"), ("h", "h"), ("j", "j"),
        ("k", "k"), ("l", "l"), ("m", "m"), ("n", "n"), ("p", "p"), ("r", "r"), ("s", "s"), ("t", "t"), ("v", "v")]
OK = set("abdefhijklmnoprstuvxyɑɛɪɔʊʉɵøœəŋɕʂʃɡːˈˌ")

# (spelling, wrong NST transcription, repair): the stems whose compounds NST transcribes without one consonant
# (`--report` counts them)
REPAIRS = [
    (re.compile("industri"), re.compile(r"In\$\}:"), r"In$d}:"),
    (re.compile("konsu[lm]ent"), re.compile(r"kOn\$\}:"), r"kOn$s}:"),
    (re.compile("ockup"), re.compile(r"(O\$k\}:\$[\"%]*)(?!p)"), r"\1p"),
    (re.compile("kooperation"), re.compile(r"kO\$pe\$a\$"), r"kU$O$pe$ra$"),
]


def syllable(syl, stress, before_primary, be_prefix):
    """One NST syllable -> list of (phone, is_vowel, retroflex)."""
    out, i = [], 0
    while i < len(syl):
        for a, b in VOWELS:
            if syl.startswith(a, i):
                if b == "e":
                    b = "ɛ" if stress or (before_primary and not be_prefix) else "ə"
                out.append((b, True, False))
                i += len(a)
                break
        else:
            for a, b in CONS:
                if syl.startswith(a, i):
                    i += len(a)
                    retro = i < len(syl) and syl[i] == "`"
                    i += retro
                    out.append((b, False, retro))
                    break
            else:
                return None
    return out


def r_contexts(w):
    """For each r of the spelling (rr counts once): the vowel letters before it (counted one by one and as groups) and
    the dentals among the consonant letters right after it, up to the next vowel letter (r + c z counts as r + s:
    forcera; morgnar `mo:$n`ar` and värld `vE:d`` have a letter between)."""
    out, letters, groups, prev_v = [], 0, 0, False
    for i, a in enumerate(w):
        v = a in VOWL
        letters += v
        groups += v and not prev_v
        prev_v = v
        if a != "r" or (i + 1 < len(w) and w[i + 1] == "r"):
            continue
        ds = set()
        for b in w[i + 1:i + 4]:
            if b in VOWL:
                break
            if b in "dtnlscz":
                ds.update({"c": "s", "z": "s", "d": "dt", "t": "dt"}.get(b, b))  # NST devoices d before s: ord`s` u:t`s`
        if ds:
            out.append(((letters, groups), ds))
    return out


def members(syls, w, parts):
    """The compound member (index into `parts`, NST field 4 split at +) of each syllable, or None when the syllable
    count cannot be matched: a member has one syllable per vowel letter, or per run of vowel letters."""
    if not parts or "".join(parts) != w or len(parts) < 2:
        return None
    for count in (lambda x: sum(c in VOWL for c in x), lambda x: len(re.findall(f"[{''.join(VOWL)}]+", x))):
        n = [count(x) for x in parts]
        if sum(n) == len(syls):
            return [m for m, k in enumerate(n) for _ in range(k)]
    return None


def convert(t, w, parts=None):
    if any(c in t for c in "_¤"):
        return None
    syls = t.split("$")
    primary = next((k for k, s in enumerate(syls) if s.startswith('"')), len(syls))
    mem = members(syls, w, parts)
    marked = [s.startswith(('"', "%")) for s in syls]
    phones = []
    for k, syl in enumerate(syls):
        mark = ""
        if syl.startswith('""'):
            mark, syl = "ˈ", syl[2:]
        elif syl.startswith('"'):
            mark, syl = "ˈ", syl[1:]
        elif syl.startswith("%"):
            mark, syl = "ˌ", syl[1:]
        # an unstressed e before the stress is ɛ: the stress of its own compound member where NST field 4 gives the
        # members (abiturient+examen: examen keeps its standalone ɛ), else the primary stress of the word
        if mem is not None and any(marked[j] for j in range(len(syls)) if mem[j] == mem[k]):
            before = any(marked[j] and mem[j] == mem[k] for j in range(k + 1, len(syls)))
            first = k == 0 or mem[k - 1] != mem[k]
            be = first and syl == "be" and parts[mem[k]].startswith("be")
        else:
            before, be = k < primary, k == 0 and syl == "be" and w.startswith("be")
        seg = syllable(syl, bool(mark), before, be)
        if seg is None:
            return None
        placed = not mark
        for p, v, r in seg:
            if v and not placed:
                phones.append((mark, False, False))
                placed = True
            phones.append((p, v, r))
    # runs of retroflexes: which of them an r of the spelling accounts for. First guess: an r with a dental after it
    # and as many vowels before it as the run (ordning, värld, bindeord; not the r of -erna for the sh of planscherna);
    # the other choices are tried too and the one whose phones align best with the spelling wins (ties: the guess).
    avail = r_contexts(w)
    starts, guess, prev_retro, last, vowels = [], [], False, "", 0
    for k, (p, v, r) in enumerate(phones):
        vowels += v
        if r and not prev_retro and last != "r":
            starts.append(k)
            hit = next((x for x in avail if vowels in x[0] and p in x[1]), None)
            if hit:
                avail.remove(hit)
            guess.append(hit is not None)
        prev_retro = r
        if p not in ("ˈ", "ˌ"):
            last = p

    def render(backed_runs):
        out, prev_retro, backed, last = [], False, False, ""
        for k, (p, v, r) in enumerate(phones):
            if r and prev_retro:
                # inside a run: an r-backed run goes on in plain dentals (sv.rs spreads the retroflex); a run with no
                # r behind it spells its sh-sound
                # (an s right after that ʃ is a plain s: lunchställe lu0n`s`$%s`t`E -> lɵnʃstɛlə)
                out.append(p if backed or p != "s" else ("s" if out and out[-1] == "ʃ" else "ʃ"))
            elif r and last == "r":
                backed = True  # Arlanda A:r$l`and: the written r accounts for the run
                if p == "s":
                    # r + retroflex s is one sound, as rs is everywhere in sv.rs (marsch mars` maʂ, särskilja)
                    del out[max(i for i, x in enumerate(out) if x == "r")]
                    out.append("ʂ")
                else:
                    out.append(p)
            elif r:
                backed = backed_runs[starts.index(k)]
                out.append(("ʂ" if p == "s" else "r" + p) if backed else ("ʃ" if p == "s" else p))
            else:
                out.append(p)
            prev_retro = r
            if p not in ("ˈ", "ˌ"):
                last = p
        return single_consonants("".join(out), w)

    choices = [tuple(guess)]
    if 0 < len(starts) <= 4:
        choices += [c for c in itertools.product((True, False), repeat=len(starts)) if c != choices[0]]
    s = min((render(c) for c in choices), key=lambda x: len(mismatches(w, x))) if len(choices) > 1 else render(choices[0])
    if s.count("ˈ") != 1 or any(ch not in OK for ch in s):
        return None
    return s


def single_consonants(s, w):
    """NST repeats a consonant across a syllable boundary (hand$land$de): one, unless the spelling doubles it."""

    def single(m):
        c = m.group(1)
        if c * 2 in w or (c == "k" and "ck" in w) or (c == "ɡ" and "gg" in w):
            return m.group(0)
        return m.group(2) + c

    # (?!x): the s of sx is the sj-sound, not a second s (polischef keeps pʊlˈiːs + sx)
    return re.sub(r"([bdfhjklmnprstvɡŋ])([ˈˌ]?)\1(?!x)", single, s)


# --- spelling <-> phone alignment: a consonant letter with no sound, a consonant sound with no letter ---
VOWL = set("aeiouyåäöéèüàáâêëîïôûæøœ")
VPH = set("aeiouyɑɛɪɔʊʉɵøœə")
LETTER = {"b": "bp", "c": "skɕʃ", "d": "dt", "f": "fv", "g": "ɡkjŋʃɕ", "h": "h", "j": "jʃɕ", "k": "kɕɡ", "l": "l", "m": "m",
          "n": "nŋ", "p": "pb", "q": "k", "r": "rʂ", "s": "sʃʂɕ", "t": "tdɕ", "v": "vf", "w": "v", "x": "ks", "z": "s"}


def _phones(p):
    out, i = [], 0
    p = p.replace("ˈ", "").replace("ˌ", "")
    while i < len(p):
        if p.startswith("sx", i):
            out.append("sx")
            i += 2
        elif p[i] == "ː" and out:
            out[-1] += "ː"
            i += 1
        else:
            out.append(p[i])
            i += 1
    return out


def _cost(w, i, ph):
    """letter w[i] read as phone ph (None: silent)"""
    L = w[i]
    prev = w[i - 1] if i else "#"
    nxt = w[i + 1] if i + 1 < len(w) else "#"
    if L in VOWL:
        if ph is None:
            return 0.4
        return 0 if ph[0] in VPH else 0.1 if ph in ("j", "v") else 9
    if ph is None:
        if prev == L or (L in "dghl" and nxt == "j") or (L == "h" and (prev in "sctgkrpd" or nxt == "v")):
            return 0  # a doubled letter, dj gj hj lj, sh ch th ..., hv
        if (L == "c" and nxt in "kh") or (L == "j" and prev in "stkg") or (L == "k" and prev == "s" and nxt in "eiyäöj"):
            return 0  # ck ch, sj tj kj gj, sk + front vowel
        if (L == "t" and nxt == "j") or (L == "g" and prev == "n") or (L in "sk" and nxt in "jh"):
            return 0  # tj, ng, skj stj sch
        return 0.2 if L == "s" and nxt in "ck" else 1
    if ph in ("sx", "ʃ", "ɕ", "ʂ"):
        return 0 if L in "sjcgtkzr" else 9
    if ph == "ŋ":
        return 0 if L in "ng" else 9
    if L == "t" and ph == "s" and w.startswith("tie", i):
        return 0  # patient pasɪˈɛnt
    return 0 if ph.rstrip("ː") in LETTER.get(L, "") else 9


def mismatches(w, p):
    """Minimum-cost alignment of the spelling with the phones; returns ("del", letter before, letter, letter after) for
    each consonant letter with no sound and ("ins", letter before, phone, letter after) for each consonant sound with
    no letter."""
    ph = _phones(p)
    n, m = len(w), len(ph)
    INF = 1e9
    D = [[INF] * (m + 1) for _ in range(n + 1)]
    B = [[None] * (m + 1) for _ in range(n + 1)]
    D[0][0] = 0
    for i in range(n + 1):
        for j in range(m + 1):
            d = D[i][j]
            if d >= INF:
                continue
            if i < n:
                c = d + _cost(w, i, None)
                if c < D[i + 1][j]:
                    D[i + 1][j], B[i + 1][j] = c, ("del", i, j)
                if j < m:
                    c = d + _cost(w, i, ph[j])
                    if c < D[i + 1][j + 1]:
                        D[i + 1][j + 1], B[i + 1][j + 1] = c, ("sub", i, j)
                    if j + 1 < m and w[i] in "xz" and ph[j].rstrip("ː") in "kɡt" and ph[j + 1] == "s" and d < D[i + 1][j + 2]:
                        D[i + 1][j + 2], B[i + 1][j + 2] = d, ("x", i, j)  # x -> ks, z -> ts
                    if i + 1 < n and w[i] == "r" and w[i + 1] in "scz" and ph[j] == "ʂ" and d < D[i + 2][j + 1]:
                        D[i + 2][j + 1], B[i + 2][j + 1] = d, ("rs", i, j)  # rs -> ʂ
            if j < m:
                c = d + (0.5 if ph[j][0] in VPH else 0.3 if ph[j] == "j" else 1)
                if c < D[i][j + 1]:
                    D[i][j + 1], B[i][j + 1] = c, ("ins", i, j)
    out, i, j = [], n, m
    while i or j:
        op, a, b = B[i][j]
        if op == "del":
            if _cost(w, a, None) >= 1:
                out.append(("del", w[a - 1] if a else "#", w[a], w[a + 1] if a + 1 < n else "#"))
            i -= 1
        elif op == "sub":
            i, j = i - 1, j - 1
        elif op == "x":
            i, j = i - 1, j - 2
        elif op == "rs":
            i, j = i - 2, j - 1
        else:
            if ph[b][0] not in VPH and ph[b] != "j":
                out.append(("ins", w[a - 1] if a else "#", ph[b], w[a] if a < n else "#"))
            j -= 1
    return out


def onset_drop(flags):
    """A consonant letter that begins a syllable (a vowel letter follows) and has no sound (h w j and the g of -gn-
    are silent in Swedish spelling)."""
    return any(op == "del" and L not in "hwj" and nxt in VOWL and not (L == "g" and nxt == "n") for op, _, L, nxt in flags)


def phone_count(p):
    return len(p.replace("ː", "").replace("ˈ", "").replace("ˌ", "").replace("sx", "S"))


def abbreviation(w, pos, tag, p):
    if tag == "ABBR":
        return True
    excess = phone_count(p) - len(w) - w.count("x")  # x is two sounds
    if not any(c in VOWL for c in w):
        return excess >= 1
    return (pos == "" and excess >= 1) or (len(w) <= 5 and excess >= 2)


def read(path, names):
    """word -> [(part of speech, ABBR/ACR field, transcription, compound members of field 4)] in file order"""
    rows = {}
    with open(path, encoding="latin-1") as f:
        for line in f:
            fld = line.rstrip("\r\n").split(";")
            # the names or the other words; acronyms (ID read i:de:), entries marked garbage or not Swedish, and capitalised spellings
            if len(fld) < 12 or fld[1].startswith("PM") != names or fld[9] == "ACR" or fld[7] == "GARB" or fld[6] != "SWE":
                continue
            if not names and not fld[0][:1].islower():
                continue
            w = unicodedata.normalize("NFC", fld[0]).lower()
            if not w.isalpha():
                continue
            parts = [unicodedata.normalize("NFC", x).lower() for x in fld[3].split("+")]
            rows.setdefault(w, []).append((fld[1], fld[9], fld[11], parts))
    return rows


def build(path, report=None):
    note = (lambda k, w: report.setdefault(k, set()).add(w)) if report is not None else (lambda k, w: None)
    words = read(path, False)
    seen = {}
    for w, rows in itertools.chain(words.items(), ((w, r) for w, r in read(path, True).items() if w not in words)):
        cands = []
        abbr = False
        for pos, tag, t, parts in rows:
            for sp, bad, good in REPAIRS:
                if sp.search(w) and bad.search(t):
                    t = bad.sub(good, t)
                    note("repaired: " + sp.pattern, w)
            c = convert(t, w, parts)
            if c is None:
                continue
            if abbreviation(w, pos, tag, c):
                abbr = True
                break
            if c not in (x[1] for x in cands):
                fl = mismatches(w, c)
                cands.append((2 * onset_drop(fl) + len(fl), c, fl))
        if abbr:
            note("left out: abbreviation", w)
            continue
        if not cands:
            continue
        best = min(cands, key=lambda x: x[0])  # min keeps the first of equal scores
        if best is not cands[0]:
            note("a later variant chosen", w)
        if onset_drop(best[2]):
            note("left out: a consonant letter with no sound", w)
            continue
        if w in words:
            seen[w] = best[1]
        # (names left out: read by their letters as EMI, and the genitive of a word, Dags: src/sv.rs reads it from the word)
        elif not (len(w) <= 3 and phone_count(best[1]) > len(w) + w.count("x") or w[-1] == "s" and best[1] == seen.get(w[:-1], "") + "s"):
            seen[w.capitalize()] = best[1]
    return seen


def main():
    if sys.argv[1] == "--report":
        rep = {}
        seen = build(sys.argv[2], rep)
        for k, v in sorted(rep.items()):
            print(f"{len(v):7d}  {k}: {' '.join(sorted(v)[:15])}")
        print(len(seen), "entries")
        return
    seen = build(sys.argv[1])
    with open(sys.argv[2], "w", encoding="utf8") as f:
        for w, c in sorted(seen.items()):
            f.write(f"{w}\t{c}\n")
    print(len(seen), "entries", file=sys.stderr)


if __name__ == "__main__":
    main()
