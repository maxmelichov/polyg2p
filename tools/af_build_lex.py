"""Afrikaans word list with readings from the NCHLT-inlang and Lwazi pronunciation dictionaries for af.lex and af.l2s.

    uv run --no-project tools/af_build_lex.py nchlt_afr.dict afrikaans.dict nchlt_afr_errors.txt OUT_DIR

Sources (SADiLaR repository, https://repo.sadilar.org):
* NCHLT-inlang Pronunciation Dictionaries v1.2 (hdl 20.500.12185/365), 15,000 Afrikaans words, CC BY 3.0 Unported.
  Attribution: Department of Arts and Culture of the government of the Republic of South Africa (DAC), Council for
  Scientific and Industrial Research (CSIR) and North-West University (NWU). nchlt_afr_errors.txt lists the misspellings
  of its word list, which are left out;
* Lwazi Afrikaans Pronunciation Dictionary v1.2 (hdl 20.500.12185/435), 5,000 words, CC BY 2.5 South Africa. Attribution:
  The Department of Arts and Culture of the Government of the Republic of South Africa; and the Meraka Institute, CSIR,
  South Africa.

Output (OUT_DIR): af_words.tsv (word<TAB>IPA) and, if target/release holds the tools, af.l2s (letter-to-sound trees trained
on it) and af.lex (the words the trees misread).

Both dictionaries give broad X-SAMPA phones without stress or length of ê ô. Changed here: the notation is the one of
src/af.rs; the vowels of ê ô û are long; the stress is placed by the rules of `stress` below (own rules: the first
syllable, not after be- ge- ver- her- ont- er-, loan endings such as -asie -eer -iteit -logie -isme), `ˈ` right before
the vowel; function words (WEAK) carry none.
"""
import argparse, os, re, subprocess, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
PHONE = {"2:": "iø", "9": "œ", "9y": "œy", "@": "ə", "@i": "əi", "@u": "œu", "A:": "ɑː", "A:r": "ɑːr", "E": "ɛ", "{": "æ", "N": "ŋ",
         "O": "ɔ", "S": "ʃ", "Z": "ʒ", "a": "ɐ", "h\\": "h", "i@": "iə", "u@": "ʊə", "g": "ɡ"}
VOW = set("øœəɑɛæɔɐiuyʊ")
WEAK = set("die n 'n is en van vir by met in op om te tot of ek jy ons jul my jou sy haar hul wat dat het was nie dit as maar so al "
           "ook nog se kan sal sou moet hy u aan".split())
# prefix -> its sounds; the stress falls after it
PREFIX = {"be": "bə", "ge": "xə", "ver": "fər", "her": "hər", "ont": "ɔnt", "er": "ər", "te": "tə"}
NOT_PREFIX = re.compile("^(beter|besig|beker|gewel|herder|herfs|erg|erns|terug|tenk|ontbyt|erf|ert|eer|geel|geen|gees|beeld|been)")
# loan endings and the place of the stressed syllable from the end of the word (1 the last); the longest match wins
ENDING = [
    ("iteit|teit|eer|eers|seer|logie|grafie|sofie|nomie|tief|sief|ief|iek|eel|ent|ant|aat|uur|ier|iers|eur|eurs|oen|iet|oon|ees|"
     "aan|ist|ment|graaf|loog|naal|iaal|raal|taal|dies|ette|esse|et|gie|fie|omie|erie|pie|ein|ie[kf]s|ente$|ê|asme$|atuur|ein", 1),
    ("iteite|teite|[^t]asie|[^s]tasie|esie|isie|osie|usie|ksie|nsie|psie|asies|isies|ksies|nsies|essie|issie|ussie|ies|isme|asme|"
     "iste|istes?|eerde|eerder|eerders|ering|erings|ale|ele|ente|ante|ate|ure|iewe|ieke|iere|ette|esse|ose|ane|ene|one|ista|ators?|ika|ino|"
     "ase|ade|ode|ude|age|êre|ore|ura|omie|ister|ese|itis|osis|esis|ama|ella|illa|ina|ona|ana|ata|eta|ando|ato|ita|anse|ense|orie", 2),
    ("iese|ium|iums|ikus|ieë|ië|ikale|eringe|erende|enisse|ologies|erie|arie|ikaans|isies?|omies|eties", 3),
]
END = [(re.compile(f"(?:{p})$"), k) for p, k in ENDING]
# derivations stressed on the syllable before the ending even when the first member is a word of its own (noodsaaklik,
# barmhartig, doeltreffende, onwaardeerbare)
DERIVED = re.compile("(like?|likheid|ige?|igheid|ende?|bare?|baarheid)$")
ADVERB = re.compile("^(daar|hier|waar)(op|by|in|mee|van|na|toe|voor|uit|om|aan|onder|oor|deur|teen|agter|heen|vandaan|tussen|binne|benewens|af|naas|sonder)$")


def stress(w, ph):
    """Index of the stressed vowel in the phone list ph, or None for a word without a vowel."""
    v = [i for i, p in enumerate(ph) if p[0] in VOW]
    if not v:
        return None
    if len(v) == 1:
        return v[0]
    if ADVERB.match(w):
        return v[1]
    s = "".join(ph)
    first = 0
    for p, x in PREFIX.items():
        if w.startswith(p) and s.startswith(x) and not NOT_PREFIX.match(w) and len(w) > len(p) + 2:
            # ver-ander, be-dryf, ge-sels: the first vowel of the stem (her-be-, ge-ver- skip both)
            first = 2 if len(v) > 2 and re.match("(be|ge|ver|her|ont)[bcdfghjklmnpqrstvwxyz]", w[len(p):]) and ph[v[1]] == "ə" else 1
            break
    if first:
        return v[first]
    best = None
    for rx, k in END:
        m = rx.search(w)
        if m and k <= len(v) and (best is None or len(m.group(0)) >= best[0]):
            best = (len(m.group(0)), k)
    if best and not TAIL.search(w) and loanlike(w, ph) and (ph[v[-best[1]]] != "ə" or re.search("is|ie[^r]|ie$|iu", w[-7:])):
        return v[-best[1]]
    m = DERIVED.search(w)
    if m:
        # the last full vowel before the ending
        n = len(re.findall("[aeiouyêôëï]+", m.group(0)))
        head = [i for i in v[: len(v) - n] if ph[i] != "ə"]
        if head and not re.search("(st|dr|kr|vl|v|h|w|kn|pl|m|n|l|r|s|t|b|d|f|g|k|p)aar(dige?)$", w):
            return head[-1]
    # vriendin, kasteel, hotel, konfyt, natuur: a two-syllable loan with the reduced u of a written o, or a feminine -in
    if len(v) == 2 and (w[1:2] == "o" and w[2:3] not in "oeiu" and len(ph) > 1 and ph[1] == "u" and ph[v[1]] != "ə" or re.search("(ndin|self|weer|tel|uur|iek|yn|saam|mekaar)$", w) and ph[v[1]] != "ə" and not TAIL.search(w) and not NATIVE.search(w[:3])):
        return v[1]
    if best is None and not NATIVE.search(w) and len(v) > 2 and re.search("[aeiou]$|[ae]s$|or$", w):
        return v[-2]
    return v[0]


# tails that are native words or loan words of their own: the compound keeps its first stress (kerkmusiek, wandade)
TAIL = re.compile(".{3,}(musiek|vakansie|dade|grade|lande|bande|hande|tande|stande|gange|kante|plante|vate|gate|mate|plate|state|name|"
                  "dame|sale|dale|skale|fase|vlae|slae|dae|prente|sente|tente|rente|mente|personeel|stasies?|jare|ware|laste?|kaste|banke|"
                  "tyd|glas|kaart|punt|dag|raad|werk|land|huis|geld|span|plan|bestuur|stelsel)$")
NATIVE = re.compile("aa|oo[^n]|ee[^rl]|uu[^r]|oe[^n]|ui|ou|y|eu|ei|w|ng|sk|gt|sg|kk|dd|bb|ooi|aai|ig|lik|heid|baar|loos|saam|ge")


def loanlike(w, ph):
    """True when the part before the ending has no letter group of the native vocabulary (nasionaal, elektrisiteit; not
    onderhandel, werknemer), or its first o is the reduced u of a loan (toneel, romaanse)."""
    if w[1:2] == "o" and w[2:3] not in "oeiu" and len(ph) > 1 and ph[1] == "u":
        return True
    head = re.sub("(iteite?|asies?|eer(de|der|ders|s)?|eringe?s?|iseer|aal|eel|uur|eurs?|oen|oon|aan|aat|een|ees|ein|teit|iekes?|ieke?s?|age|logie)$", "", w)
    return not NATIVE.search(head[1:] if head[:1] == "w" else head)


def convert(w, sampa):
    ph = [PHONE.get(p, p) for p in sampa.split()]
    # w after k d t s (kwaad, dwaal, twee) is written v, as espeak-ng does
    ph = ["v" if p == "w" and "w" in w else p for p in ph]
    # the affricates of the lexicon are two phones each; ai aai oi ooi oei eeu are two vowels: one nucleus
    out = []
    for p in ph:
        if p == "i" and out and out[-1] in ("ɐ", "ɑː", "ɔ", "ʊə", "u") or p == "u" and out and out[-1] == "i" and "eeu" in w:
            out[-1] += p
        else:
            out.append(p)
    for letter, short, long in (("ê", ("ɛ", "æ"), "ː"), ("ô", ("ɔ",), "ː"), ("û", ("œ",), "ː")):
        if letter in w:
            k = next((i for i, p in enumerate(out) if p in short), None)
            if k is not None:
                out[k] += long
    return out


def main():
    ap = argparse.ArgumentParser()
    for x in ("nchlt", "lwazi", "errors", "out"):
        ap.add_argument(x)
    a = ap.parse_args()
    bad = {l.split("\t")[0].strip() for l in open(a.errors, encoding="utf8") if l.strip()}
    lex = {}
    # Lwazi first, so that the later, larger dictionary overrides it
    for path in (a.lwazi, a.nchlt):
        for l in open(path, encoding="utf8"):
            f = l.rstrip("\n").split("\t")
            w = f[0].strip().lower()
            if len(f) < 2 or w in bad or not w or not all(c.isalpha() or c == "'" for c in w):
                continue
            if path == a.nchlt or w not in lex:
                lex[w] = convert(w, f[1])
    os.makedirs(a.out, exist_ok=True)
    tsv = os.path.join(a.out, "af_words.tsv")
    with open(tsv, "w", encoding="utf8") as o:
        for w in sorted(lex):
            ph = lex[w]
            k = None if w in WEAK else stress(w, ph)
            o.write(f"{w}\t{''.join('ˈ' * (i == k) + p for i, p in enumerate(ph))}\n")
    print(len(lex), "words", file=sys.stderr)
    bins = os.path.join(ROOT, "target", "release")
    if os.path.exists(os.path.join(bins, "train_l2s")):
        l2s, exc = os.path.join(a.out, "af.l2s"), os.path.join(a.out, "af_exc.tsv")
        subprocess.run([os.path.join(bins, "train_l2s"), tsv, l2s, "--trees", "9", "--gain", "3", "--bag", "100", "--feat", "40",
                        "--vowels", "aeiouyáàâäéèêëíïóôöúûü", "--exceptions", exc], check=True)
        with open(exc, "a", encoding="utf8") as o:
            # src/af.rs reads an unlisted word with one of these letters by rule: list all of them
            have = {l.split("\t")[0] for l in open(exc, encoding="utf8")}
            o.writelines(f"{l}" for l in open(tsv, encoding="utf8") if re.search("[cqxz]", l.split("\t")[0]) and l.split("\t")[0] not in have)
        subprocess.run([os.path.join(bins, "build_lex"), exc, os.path.join(a.out, "af.lex")], check=True)


if __name__ == "__main__":
    main()
