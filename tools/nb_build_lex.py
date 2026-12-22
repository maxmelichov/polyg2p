"""Norwegian Bokmål lexicon from NB Uttale (Språkbanken, National Library of Norway, CC0) -> nb.lex.

    uv run --no-project tools/nb_build_lex.py e_written_pronunciation_lexicon.csv nor030224NST.pron OUT_DIR [--held N]

Sources, both with the licence field "CC Zero (public domain)":
* NB Uttale, https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-79/ (nb_uttale_leksika.zip, the file of
  the East Norwegian dialect area in its "written" style, i.e. manuscript-read Bokmål): the readings;
* the NST Pronunciation Lexicon for Norwegian Bokmål it is based on,
  https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-23/ (no.leksikon.tar.gz, Latin-1, `;`-separated:
  0 spelling, 1 part of speech, 7 garbage flag, 9 ABBR/ACR, 11 the main transcription, 32 lemma): which rows are
  abbreviations, acronyms or garbage, and the lemma of each word for the held-out split.

Output (OUT_DIR): nb_words.tsv (word<TAB>IPA, lower-case keys), nb_alt.tsv (the words whose participle differs from the
definite noun: landet `lˈɑnə` / har landet `lˈɑnət`; src/nb.rs picks by the word before) and, if target/release holds the
tools, nb.l2s (letter-to-sound trees trained on nb_words.tsv, src/l2s.rs) and nb.lex (only what the trees misread, and
nb_alt.tsv). With --held N, words whose lemma has sha256("nb-held|" + lemma) % N == 0 go to nb_held.tsv and are left out of the
lexicon, with every inflected form of the lemma: that split scores the engine on words it has never seen.

Notation (that of sv.rs and da.rs): the stress mark `ˈ`/`ˌ` right before the vowel, length `ː` on vowels only (a consonant
after a short stressed vowel is always long, so it is not marked), the two tone accents not marked. NoFAbet AEH -> æ,
YH -> y (the short vowel; length tells it from yː), UH -> ʉ, OH -> ʊ, KJ -> ç, SJ -> ʃ, RS RT RD RN RL -> ʂ ʈ ɖ ɳ ɭ,
the diphthongs AEJ AEW OEJ AJ OAJ OU -> æɪ æʉ œy ɑɪ ɔy oʊ. The syllabic consonants NX LX MX, and RNX RLX after a
retroflex, are ə + the plain consonant: the lexicon writes both NX and AX N for the same ending. RNX after a vowel is the r
of the stem and the ending (leiren `lˈæɪrən`).

Left out: abbreviations, acronyms, garbage and multi-word rows, words without a vowel letter, and words of two syllables or
more with no stress mark.
"""
import argparse, collections, csv, hashlib, os, re, subprocess, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
VOWELS = {"AA": "ɑː", "AE": "æː", "AEH": "æ", "AEJ": "æɪ", "AEW": "æʉ", "AH": "ɑ", "AJ": "ɑɪ", "AX": "ə", "EE": "eː", "EH": "ɛ",
          "IH": "ɪ", "II": "iː", "OA": "oː", "OAH": "ɔ", "OAJ": "ɔy", "OE": "øː", "OEH": "œ", "OEJ": "œy", "OH": "ʊ",
          "OO": "uː", "OU": "oʊ", "UH": "ʉ", "UU": "ʉː", "YH": "y", "YY": "yː"}
CONS = {"B": "b", "D": "d", "F": "f", "G": "ɡ", "H": "h", "J": "j", "K": "k", "KJ": "ç", "L": "l", "M": "m", "N": "n", "NG": "ŋ",
        "P": "p", "R": "r", "RD": "ɖ", "RL": "ɭ", "RN": "ɳ", "RS": "ʂ", "RT": "ʈ", "S": "s", "SJ": "ʃ", "T": "t", "V": "v", "W": "w"}
SYLL = {"NX": "ən", "LX": "əl", "MX": "əm", "RX": "ər", "RNX": "ən", "RLX": "əl"}
RETRO = {"RT", "RD", "RN", "RL", "RS"}
CLOSED = ["PN", "DT", "PP", "KN", "RG", "RO", "AB", "IN"]
# Function words, which running text reads without stress (own list; readings among those of the lexicon)
FUNC = dict(x.split(":") for x in (
    "i:ɪ og:ɔ å:ɔ er:ær det:deː på:poː en:ən et:ət ei:æɪ av:ɑːv for:fɔr med:meː de:diː du:dʉː om:ɔm den:dɛn så:soː fra:frɑː "
    "men:mɛn ble:bleː var:vɑːr at:ɑt til:tɪl som:sɔm har:hɑːr jeg:jæɪ han:hɑn hun:hʉn vi:viː når:nɔr kan:kɑn skal:skɑl "
    "vil:vɪl må:moː man:mɑn ved:veː mot:muːt dem:dɛm oss:ɔs meg:mæɪ deg:dæɪ seg:sæɪ ham:hɑm sin:sɪn si:siː sitt:sɪt "
    "min:mɪn din:dɪn enn:ɛn hos:hʊs").split())
# Frequent words whose first reading by part of speech is not the usual one (own list)
FIX = dict(x.split(":") for x in (
    "der:dˈæːr hva:vˈɑː da:dˈɑː også:ˈɔsɔ tid:tˈiːd sted:stˈeːd råd:rˈoːd død:dˈøːd verden:vˈærdən verdens:vˈærdəns "
    "via:vˈiːɑ hvorfor:vˈʊrfɔr hender:hˈɛnər hende:hˈɛnə vende:vˈɛnə vender:vˈɛnər ild:ˈɪl live:lˈiːvə planet:plɑnˈeːt "
    "synd:sˈyn mene:mˈeːnə lyst:lˈyst kurs:kˈʉʂ side:sˈiːdə mente:mˈeːntə bor:bˈuːr ser:sˈeːr ber:bˈeːr ler:lˈeːr "
    "time:tˈiːmə tape:tˈɑːpə økt:ˈøːkt vent:vˈɛnt vist:vˈiːst bladet:blˈɑːdə master:mˈɑstər avis:ɑvˈiːs hjernen:jˈæːɳən "
    "bak:bˈɑːk gir:jˈiːr videre:vˈiːdərə uten:ˈʉːtən utenfor:ˈʉːtənfˌɔr dessuten:dəsˈʉːtən selge:sˈɛlɡə tredje:trˈeːdjə "
    "flink:flˈɪŋk flinke:flˈɪŋkə milliarder:mɪlɪˈɑrdər milliard:mɪlɪˈɑrd").split())
# -et words that are far more often the participle than the noun
PARTICIPLE = set(
    "laget funnet kommet skrevet ønsket snakket knyttet kastet stoppet byttet giftet dekket drevet savnet hoppet ledet merket "
    "preget dukket passet fanget kåret lukket skiftet siktet såret krysset slettet sparket rykket tegnet løftet varslet kuttet "
    "fengslet koblet revet stiftet festet regnet handlet plukket hentet ventet startet endret åpnet svart ringt rettet brutt".split())


def convert(nofabet):
    """One NoFAbet transcription -> IPA, or None if it holds a symbol outside the table. A phrase (`_`: spelled
    acronyms, multi-word rows) keeps one primary stress, the last one."""
    out = []
    toks = [t for t in nofabet.split() if t != "_"]
    prim = [i for i, t in enumerate(toks) if t[-1] in "12"]
    for i, t in enumerate(toks):
        base, tone = t.rstrip("0123"), t[-1] if t[-1].isdigit() else ""
        mark = "" if tone in ("", "0") else "ˌ" if tone == "3" or i != prim[0] else "ˈ"
        if base in VOWELS:
            out.append(mark + VOWELS[base])
        elif base in SYLL:
            out.append(("r" if base in ("RNX", "RLX") and i and toks[i - 1].rstrip("0123") not in RETRO else "") + SYLL[base])
        elif base in CONS:
            out.append(CONS[base])
        else:
            return None
    s = "".join(out)
    # one consonant at a seam written twice (sokkel k k, støtte t t) is one long consonant
    s = re.sub(r"([bdfhjklmnprstvɡŋçʃʂʈɖɳɭ])([ˈˌ]?)\1", r"\2\1", s)
    return s


def read_nst(path):
    """(set of (spelling, part of speech) to skip, word -> lemma, word -> main SAMPA transcription)"""
    skip, lemma = set(), {}
    for line in open(path, encoding="latin-1"):
        f = line.rstrip("\r\n").split(";")
        if len(f) < 33:
            continue
        w = f[0]
        if f[7] == "GARB" or f[9] in ("ABBR", "ACR") or "_" in f[3]:
            skip.add((w, f[1]))
        lemma.setdefault(w.lower(), f[32].split("|")[0].lower() or w.lower())
    return skip, lemma


SALT = "nb-held|"


def held(lemma, n):
    return n > 0 and int(hashlib.sha256((SALT + lemma).encode()).hexdigest(), 16) % n == 0


def read_rows(path, skip):
    """word -> [(is lower-case spelling, part of speech, IPA)]"""
    rows, bad = collections.defaultdict(list), 0
    for r in csv.DictReader(open(path, encoding="utf8")):
        w, pos, t = r["wordform"], r["pos"], r["nofabet_transcription"]
        if (w, pos) in skip or not w.isalpha() or "_" in t:
            continue
        ipa = convert(t)
        if ipa is None:
            bad += 1
            continue
        if not re.search("[aeiouyæøåäöüéèêóòô]", w.lower()) or "ˈ" not in ipa and len(re.findall("[ɑæeəɛɪioɔøœʊuʉy]+", ipa)) > 1:
            continue
        rows[w.lower()].append((w == w.lower(), pos.split("|")[0], ipa))
    return rows, bad


def choose(w, cands):
    """(default reading, participle reading or None) of a word"""
    if w in FUNC:
        return FUNC[w], None
    if w in FIX:
        return FIX[w], None
    cands = [c for c in cands if c[0]] or cands
    pos = collections.defaultdict(list)
    for _, p, t in cands:
        pos[p].append(t)
    first = lambda ts: max(dict.fromkeys(ts), key=lambda t: (ts.count(t), -ts.index(t)))
    for p in CLOSED:
        if p in pos:
            return first(pos[p]), None
    # -er: the -ere verbs' imperative (planer! plɑnˈeːr) is not what text has (planer plˈɑːnər)
    if w.endswith("er") and "VB" in pos:
        vb = [t for t in pos["VB"] if not t.endswith("ˈeːr") or w.endswith("eer")]
        if vb or len(pos) > 1:
            pos["VB"] = vb
            if not vb:
                del pos["VB"]
    # -et: the definite noun has a silent t, the participle does not
    if w.endswith("et") and "NN" in pos:
        nn, part = first(pos["NN"]), next((t for q in ("VB", "JJ") for t in pos.get(q, []) if t.endswith("ət")), None)
        if part and nn.endswith("ə"):
            return (part, None) if w in PARTICIPLE else (nn, part)
    for p in ("JJ", "NN", "VB", "", "PM"):
        if p in pos:
            return first(pos[p]), None
    return first([c[2] for c in cands]), None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("uttale")
    ap.add_argument("nst")
    ap.add_argument("out")
    ap.add_argument("--held", type=int, default=0)
    ap.add_argument("--salt", default=SALT, help="another held-out split")
    a = ap.parse_args()
    globals()["SALT"] = a.salt
    skip, lemma = read_nst(a.nst)
    rows, bad = read_rows(a.uttale, skip)
    lex, alt = {}, {}
    for w, c in rows.items():
        # NB Uttale lists tjue and its compounds with tj; the spoken form is ç (tjue `çˈʉːə`)
        c = [(l, p, "ç" + t[2:] if w.startswith("tju") and t.startswith("tj") else t) for l, p, t in c]
        lex[w], alt[w] = choose(w, c)
    for w, t in {**FUNC, **FIX}.items():
        lex.setdefault(w, t)
    os.makedirs(a.out, exist_ok=True)
    nh = 0
    tsv = os.path.join(a.out, "nb_words.tsv")
    with open(os.path.join(a.out, "nb_alt.tsv"), "w", encoding="utf8") as o:
        for w in sorted(alt):
            if alt[w] and not held(lemma.get(w, w), a.held):
                o.write(f"{w}\t{lex[w]}\t{alt[w]}\n")
    with open(tsv, "w", encoding="utf8") as o, open(os.path.join(a.out, "nb_held.tsv"), "w", encoding="utf8") as h:
        for w in sorted(lex):
            if held(lemma.get(w, w), a.held):
                h.write(f"{w}\t{lex[w]}\n")
                nh += 1
            else:
                o.write(f"{w}\t{lex[w]}\n")
    print(f"{len(lex)} words ({bad} rows with other symbols), {sum(map(bool, alt.values()))} noun / participle pairs, {nh} held out", file=sys.stderr)
    bins = os.path.join(ROOT, "target", "release")
    if os.path.exists(os.path.join(bins, "train_l2s")):
        l2s, exc = os.path.join(a.out, "nb.l2s"), os.path.join(a.out, "nb_exc.tsv")
        subprocess.run([os.path.join(bins, "train_l2s"), tsv, l2s, "--trees", "5", "--gain", "8", "--bag", "100", "--feat", "40",
                        "--exceptions", exc, "--test", os.path.join(a.out, "nb_held.tsv")], check=True)
        # an alt line starts with the default reading, so the default stays first when a word is in both files
        with open(exc, "a", encoding="utf8") as o:
            o.write(open(os.path.join(a.out, "nb_alt.tsv"), encoding="utf8").read())
        subprocess.run([os.path.join(bins, "build_lex"), exc, os.path.join(a.out, "nb.lex")], check=True)


if __name__ == "__main__":
    main()
