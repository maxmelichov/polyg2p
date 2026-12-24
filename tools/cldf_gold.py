"""Word lists with spelling and IPA from CLDF datasets of github.com/lexibank, for tools/eval_rules.py. Evaluation only: nothing
of them is in the package.

  nelex_CODE      NorthEuraLex 0.9 (Dellert et al. 2020), CC BY 4.0. The IPA was made from the spelling by the authors' own
                  transducers: a score is agreement with their reading of the grammars, not with a speaker.
  iecor_CODE      IE-CoR (Heggarty et al. 2023), CC BY 4.0. Phonemic column, else the phonetic one, by the expert for the language.
  johansson_CODE  Johansson et al. 2020, "The typology of sound symbolism", CC BY 4.0. Words of dictionaries in the spelling of
                  the dictionary, transcribed by the authors. Five dictionaries write a phonetic alphabet of their own; their words
                  are put into the spelling in use letter by letter (RESPELL), so that these lists test the rules, not the spelling.

  walworth_rar    Walworth 2018, "Polynesian segmented data", CC BY 4.0. Its notation (aa for ā, a grave accent for a glottal stop before the
                  vowel) is put into the spelling with RESPELL too.

usage: uv run tools/cldf_gold.py [--out sources] [--clones DIR] [LIST ...]      (no LIST: all of them)
Each list is `word TAB ipa`; affixes, phrases and entries with an unclear number of forms are left out.
"""
import argparse
import csv
import os
import re
import subprocess
import unicodedata

SETS = {  # prefix: (repository, commit, columns of the spelling, columns of the IPA)
    "nelex": ("northeuralex", "e9a8119f25cf6078299132d8c4e7db338d46ff23", ["Value"], ["Form"]),
    "iecor": ("iecor", "dd1ebc997bc38c824fb18a1ef234bbf2c229420b", ["native_script", "Value"], ["Phonemic", "phon_form"]),
    "johansson": ("johanssonsoundsymbolic", "109c32749f9d7c25b439c0b4541912a31d685686", ["Orthography"], ["Form"]),
    "walworth": ("walworthpolynesian", "515aa7fd5210949e79b57d5dd5dfb8a8ae9644d7", ["Value"], ["Segments"]),
}
LISTS = {  # rule file: language id in the dataset
    "nelex": {
        "ab": "abk", "ady": "ady", "ale": "ale", "av": "ava", "ba": "bak", "br": "bre", "bua": "bua", "ce": "che", "ckt": "ckt",
        "cv": "chv", "cy": "cym", "dar": "dar", "ddo": "ddo", "eu": "eus", "evn": "evn", "ga": "gle", "gld": "gld", "is": "isl",
        "kl": "kal", "koi": "koi", "krl": "krl", "ku": "kmr", "kv": "kpv", "lbe": "lbe", "lez": "lez", "liv": "liv", "mdf": "mdf",
        "mhr": "mhr", "mns": "mns", "mrj": "mrj", "myv": "myv", "niv": "niv", "olo": "olo", "os": "oss", "sah": "sah", "se": "sme",
        "sjd": "sjd", "sma": "sma", "smj": "smj", "smn": "smn", "sms": "sms", "tt": "tat", "udm": "udm", "vep": "vep", "xal": "xal",
        "yrk": "yrk", "yux": "yux",
    },
    "iecor": {
        "ae": "128", "ang": "298", "as": "272", "bho": "222", "br": "229", "csb": "175", "cu": "100", "cy": "236", "dlm": "207",
        "dsb": "47", "dum": "300", "fo": "23", "fur": "122", "ga": "38", "gd": "115", "gmh": "299", "gmy": "173", "goh": "295",
        "got": "303", "grc": "110", "hsb": "48", "is": "36", "ks": "40", "ku": "118", "lmo": "311", "ltg": "190", "mag": "144",
        "mai": "111", "nap": "189", "nn": "304", "non": "302", "ofs": "301", "os": "124", "osp": "204", "osx": "297", "pal": "178",
        "peo": "131", "pox": "176", "rue": "249", "sa": "105", "sc": "62", "sog": "271", "txb": "82", "wa": "76", "xbc": "278",
        "xcl": "129", "xto": "81", "zlw-opl": "238",
    },
    "walworth": {"rar": "Rarotongan"},
    "johansson": {
        "arn": "Mapudungun", "ay": "Aymara", "cbi": "Chachi", "gn": "Guarani", "guc": "Wayuu", "hai": "Haidanorthern", "kgp": "Kaingang",
        "kwk": "Kwakiutl", "lkt": "Lakota", "miq": "Miskito", "niv": "Nivkh", "one": "Oneida", "pbb": "Paez", "qui": "Quileute",
        "rif": "Tarifit", "sux": "Sumerian", "yux": "Yukaghir", "zun": "Zuni",
    },
}


PHONETIC = {"xcl", "txb", "xto"}  # the phonemic column of these has stems cut into morphemes
ROMAN = {"pal", "sog", "peo"}  # these rule files read the transcription, not the script, which leaves vowels out

RESPELL = {
    "rar": "a\u0300 ʻa e\u0300 ʻe i\u0300 ʻi o\u0300 ʻo u\u0300 ʻu ' ʻ aa ā ee ē ii ī oo ō uu ū",  # letters of the dictionary -> letters of the spelling in use, in this order; "\u0337" is the bar of a crossed c
    "ay": "ʰ h ˀ ʼ lʸ ll ɲ ñ č ch š sh ḳ q x j χ x",
    "cbi": "' _ ch C h j C ch Φ f ʸ y lʸ ll ly ll ɲ ñ č ch š sh ʔ ʼ c\u0337 ts",
    "guc": "ch C h j C ch ɨ ü č ch š sh ľ l r\u0303 r ʔ ʼ",
    "pbb": "' _ xʸ jʸ x j y\u0303 ñ kʸ kx pʸ px tʸ tx dʸ dx gʸ gx bʸ bx zʸ zx sʸ sx nʸ nx lʸ lx hʸ jx š sx ž zx č çx c\u0337 ç Φ f β v ɣ g ʔ ʼ ʸ x a\u0303 ä e\u0303 ë i\u0303 ï u\u0303 ü",
    "zun": "a\u0304 a: e\u0304 e: i\u0304 i: o\u0304 o: u\u0304 u: ʔ ʼ ˀʸ ʼy ˀʷ ʼw ˀ ʼ ʸ y ʷ w c\u030c ch s\u030c sh c\u0337 ts ɬ ł",
}


def respell(c, w):
    t = RESPELL[c].split()
    w = unicodedata.normalize("NFD", w)
    for a, b in zip(t[::2], t[1::2]):
        w = w.replace(unicodedata.normalize("NFD", a), "" if b == "_" else b)
    return unicodedata.normalize("NFC", w)


def forms(s):
    """`попєлъ, пєпєлъ` -> both; what stands behind ≠ is another word; marks of doubt are dropped."""
    s = unicodedata.normalize("NFC", s.split("≠")[0])
    s = re.sub(r"\(\?\)|[*?!]|[⁰¹²³⁴-⁹]+$", "", s)
    return [w.strip() for w in s.split(",")]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("lists", nargs="*")
    ap.add_argument("--out", default="sources")
    ap.add_argument("--clones", default="sources/clones")
    a = ap.parse_args()
    csv.field_size_limit(10**9)
    for pre, (repo, commit, spell, ipa) in SETS.items():
        want = {i: c for c, i in LISTS[pre].items() if not a.lists or f"{pre}_{c}" in a.lists}
        if not want:
            continue
        d = os.path.join(a.clones, repo)
        if not os.path.isdir(d):
            subprocess.run(["git", "clone", "-q", "--filter=blob:none", "--no-checkout", f"https://github.com/lexibank/{repo}", d], check=True)
        txt = subprocess.run(["git", "-C", d, "show", f"{commit}:cldf/forms.csv"], capture_output=True, text=True, check=True).stdout
        out = {}
        for r in csv.DictReader(txt.splitlines()):
            if r["Language_ID"] not in want:
                continue
            c = want[r["Language_ID"]]
            w, p = (next((r[k] for k in cols if r.get(k)), "") for cols in (spell[::-1] if c in ROMAN else spell, ipa[::-1] if c in PHONETIC else ipa))
            if ipa == ["Segments"]:
                p = "".join(x.split("/")[-1] for x in p.split() if x not in "+_")
            w, p = forms(w), forms(p.replace("_", " "))
            if len(w) != len(p):
                continue
            for x, y in zip(w, p):
                # an affix, a stem, a phrase or a form with optional letters is not a word that can be read aloud
                if x and y and not re.search(r"[\s()/\[\]~<>=]", x + y) and x[0] not in "-–" and x[-1] not in "-–" and y[-1] not in "-–":
                    out.setdefault(c, []).append((x, y.replace("-", "")))  # (morpheme boundaries)
        for c, rows in sorted(out.items()):
            if (pre, c) == ("iecor", "mag"):  # this list writes t̪ d̪ for the dentals and plain t d for the retroflexes
                rows = [(x, re.sub("t(?![\u032a\u0361ʃ])", "ʈ", re.sub("d(?![\u032a\u0361ʒ])", "ɖ", y))) for x, y in rows]
            if pre in ("johansson", "walworth") and c in RESPELL:
                rows = [(respell(c, x), y) for x, y in rows]
            f = os.path.join(a.out, f"{pre}_{c}.tsv")
            with open(f, "w", encoding="utf8") as h:
                h.writelines(f"{x}\t{y}\n" for x, y in dict.fromkeys(rows))
            print(f, len(rows))


if __name__ == "__main__":
    main()
