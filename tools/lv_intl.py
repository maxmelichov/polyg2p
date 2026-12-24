"""data/lv_intl.txt: stems with an o that at least three groups of languages share (src/lv.rs, `shared_stem`).

Latvian spells the diphthong uo and the plain o of loans with one letter. A loan such as kino, romāns, tomāts is known by its stem
standing in the words of many other languages. No Latvian word list is used, and no word is taken out by hand.

usage: python3 tools/lv_intl.py latest-lexemes.json.gz cmudict.dict SENTENCES_DIR > data/lv_intl.txt
  latest-lexemes.json.gz   https://dumps.wikimedia.org/wikidatawiki/entities/ (CC0 1.0): the lemmas
  cmudict.dict             https://github.com/cmusphinx/cmudict (BSD style licence)
  SENTENCES_DIR            LANG.txt = server/data/LANG/sentence-collector.txt of https://github.com/common-voice/common-voice (CC0 1.0)
"""
import collections, gzip, json, os, re, sys, unicodedata

# languages by group: a stem counts once in a group
GROUP = {"en": "en", "de": "de", "nl": "de", "sv": "no", "da": "no", "nb": "no", "nn": "no", "es": "ro", "it": "ro", "pt": "ro", "ro": "ro", "fr": "ro",
         "ca": "ro", "et": "fi", "fi": "fi", "tr": "tr", "hu": "hu", "eu": "eu", "id": "ms", "ms": "ms", "pl": "sl", "cs": "sl", "sk": "sl"}
QID = {"Q1860": "en", "Q188": "de", "Q9027": "sv", "Q9035": "da", "Q9043": "nb", "Q25167": "nb", "Q25164": "nn", "Q1321": "es", "Q652": "it", "Q5146": "pt",
       "Q7913": "ro", "Q150": "fr", "Q7411": "nl", "Q9072": "et", "Q1412": "fi", "Q9067": "hu", "Q256": "tr", "Q809": "pl", "Q9056": "cs", "Q9058": "sk",
       "Q7026": "ca", "Q8752": "eu", "Q9237": "ms", "Q9240": "id"}
# what src/lv.rs knows without the list; Dobele is a town of Latvia
KNOWN = re.compile("dobel$|kom|trans|inter|auto|tele|elektr|prog|prod|prob|termo|kilo|sport|modern|metod|mobil|anatom|o[pb]|or[^aeiou]|kon[^aeiou]|"
                   ".*(ion|skop|drom|olog|katalog|epilog|import|eksport|diplom|onom)")


def base(w):
    w = "".join(c for c in unicodedata.normalize("NFD", w.lower()) if not unicodedata.combining(c))
    for a, b in ("ßs", "øo", "æe", "łl", "ıi", "đd"):
        w = w.replace(a, b * 2 if a == "ß" else b)
    return w


def fold(w, lang):
    """One spelling for all languages, the one of `folded` in src/lv.rs."""
    w = base(w)
    if lang == "pl":
        w = re.sub("sz|cz", "s", w).replace("rz", "r")
    w = re.sub("sch|sh|ch(?=[ei])", "s", w)
    for a, b in (("ph", "f"), ("th", "t"), ("qu", "kv"), ("x", "ks"), ("ck", "k"), ("ch", "k")):
        w = w.replace(a, b)
    w = re.sub("c(?=[eiy])", "s", w)
    for a, b in zip("czyjwh", ("k", "s", "i", "i", "v", "")):
        w = w.replace(a, b)
    if lang in ("en", "fr", "nl"):
        w = w.replace("ou", "u")
    return re.sub(r"(.)\1+", r"\1", w)


def stems(w, lang):
    f = fold(w, lang)
    r = {f, re.sub("[aeiou]+$", "", f)}
    if lang in ("es", "pt", "ro", "it", "ca", "fr", "en"):
        r.add(re.sub("[aeiou]*s$", "", f))
    return {x for x in r if len(x) >= 3}


def main():
    lexemes, cmu, folder = sys.argv[1:4]
    have = collections.defaultdict(set)

    def add(w, lang):
        # lower-case words only; German writes every noun with a capital
        if re.fullmatch(r"[^\W\d_]+", w) and (w.islower() or lang == "de"):
            for k in stems(w, lang):
                have[k].add(GROUP[lang])

    with gzip.open(lexemes, "rt", encoding="utf8") as f:
        for line in f:
            m = re.search(r'"language":"(Q\d+)"', line)
            if m and m[1] in QID:
                for v in json.loads(line.strip().rstrip(","))["lemmas"].values():
                    add(v["value"], QID[m[1]])
    for line in open(cmu, encoding="utf8"):
        add(line.split()[0], "en")
    for name in sorted(os.listdir(folder)):
        lang = name.split(".")[0].split("-")[0]
        if lang in GROUP and name.endswith(".txt"):
            for w in set(re.findall(r"[^\W\d_]+", open(os.path.join(folder, name), encoding="utf8").read())):
                add(w, lang)

    n = lambda k: len(have.get(k, ()))
    good = lambda k: len(k) >= 5 and n(k) >= 3 or len(k) == 4 and n(k) >= 5
    # a stem of one syllable says too little: kok-, skol-, torn- are in many languages too, but old in Latvian and read with uo
    long = lambda k: len(re.findall("[aeiou]+", k)) >= 2
    out = []
    for k in have:
        if (not good(k) or "o" not in k or len(k) > 11 or not re.fullmatch("[abdegiklmnoprstuv]+", k) or k[-1] in "aeiu" or not long(k) or KNOWN.match(k)
                or k[-1] == "s" and good(k[:-1])):
            continue
        out.append(k + ("+" if n(k) >= 5 else ""))
    print("# stems with o shared by three groups of languages and more, + by five and more (tools/lv_intl.py; Wikidata lexemes CC0, CMUdict, Common Voice CC0)")
    print("\n".join(sorted(out)))


if __name__ == "__main__":
    main()
