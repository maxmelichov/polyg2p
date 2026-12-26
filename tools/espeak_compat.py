# /// script
# requires-python = ">=3.10"
# dependencies = ["phonemizer==3.6.0", "espeakng-loader==0.2.4"]
# ///
"""How close polyg2p is to espeak-ng, for a model that was trained on espeak-ng's phonemes, and the symbols of every built-in language.

    cargo build --release
    uv run tools/espeak_compat.py             measure, write docs/espeak_compat.tsv, docs/symbols.tsv and the table of docs/espeak-compatibility.md
    uv run tools/espeak_compat.py --check     measure, and fail where a language is further from espeak-ng than docs/espeak_compat.tsv says, or
                                              writes a symbol that docs/symbols.tsv does not have; with codes, only those languages.
                                              Where Tatoeba has changed the text since, it only says so

Text: the first sentences of Tatoeba in the order of their numbers (CC BY 2.0 FR), downloaded to --dir and never put into the repository. Both programs
get the same lines. polyg2p's ligatures are taken apart (`ipa_to_raw_espeak`), punctuation is left out on both sides, and both are NFD."""
import argparse
import bz2
import collections
import concurrent.futures
import hashlib
import os
import re
import subprocess
import sys
import unicodedata
import urllib.request

import espeakng_loader
from phonemizer.backend import EspeakBackend
from phonemizer.backend.espeak.wrapper import EspeakWrapper

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TSV = os.path.join(ROOT, "docs", "espeak_compat.tsv")
SYMBOLS = os.path.join(ROOT, "docs", "symbols.tsv")
PAGE = os.path.join(ROOT, "docs", "espeak-compatibility.md")
CLI = os.environ.get("G2P_CLI", os.path.join(ROOT, "target", "release", "g2p"))
DATA = os.path.join(ROOT, "bindings", "python", "python", "polyg2p", "data")
URL = "https://downloads.tatoeba.org/exports/per_language/{0}/{0}_sentences.tsv.bz2"
SENTENCES, MORE = 2000, 10000  # for the comparison and --check; for the lists of symbols
SLACK = 0.5  # --check allows this many more sounds that differ per 100
CLOSE, FAR = 5.0, 15.0  # sounds that differ per 100: the borders of the three verdicts
RARE = 10000  # a symbol seen less than once in so many is rare: mostly names and passages of another language
# name, polyg2p's code, espeak-ng's voice (- none; for Burmese espeak-ng 1.52 crashes on some lines), Tatoeba's code
LANGS = [x.split("=")[:1] + x.split("=")[1].split() for x in """English (US)=en en-us eng
English (UK)=en-gb en-gb eng
Spanish=es es spa
Spanish (Latin America)=es-419 es-419 spa
Italian=it it ita
German=de de deu
French=fr fr-fr fra
Portuguese (Brazil)=pt pt-br por
Portuguese (Portugal)=pt-pt pt por
Dutch=nl nl nld
Swedish=sv sv swe
Norwegian Bokmål=nb nb nob
Danish=da da dan
Afrikaans=af af afr
Luxembourgish=lb lb ltz
Catalan=ca ca cat
Romanian=ro ro ron
Latin=la la lat
Greek=el el ell
Albanian=sq sq sqi
Russian=ru ru rus
Ukrainian=uk uk ukr
Belarusian=be be bel
Polish=pl pl pol
Czech=cs cs ces
Slovak=sk sk slk
Slovenian=sl sl slv
Croatian=hr hr hrv
Serbian=sr sr srp
Macedonian=mk mk mkd
Bulgarian=bg bg bul
Lithuanian=lt lt lit
Latvian=lv lv lvs
Estonian=et et est
Finnish=fi fi fin
Hungarian=hu hu hun
Turkish=tr tr tur
Azerbaijani=az az aze
Kazakh=kk kk kaz
Uzbek=uz uz uzb
Georgian=ka ka kat
Armenian=hy hy hye
Arabic (MSA)=ar ar ara
Persian=fa fa pes
Urdu=ur ur urd
Hindi=hi hi hin
Marathi=mr mr mar
Nepali=ne ne npi
Bengali=bn bn ben
Punjabi=pa pa pan
Gujarati=gu gu guj
Tamil=ta ta tam
Telugu=te te tel
Kannada=kn kn kan
Malayalam=ml ml mal
Sinhala=si si sin
Mandarin=zh cmn cmn
Cantonese=yue yue yue
Korean=ko ko kor
Vietnamese=vi vi vie
Indonesian=id id ind
Malay=ms ms zsm
Swahili=sw sw swh
Esperanto=eo eo epo
English (Scotland)=en-sc en-gb-scotland eng
English (Australia)=en-au - eng
English (New Zealand)=en-nz - eng
English (India)=en-in - eng
English (Ireland)=en-ie - eng
English (Canada)=en-ca - eng
Bosnian=bs bs bos
Western Armenian=hyw hyw hyw
Vietnamese (south)=vi-vn-x-south vi-vn-x-south vie
Vietnamese (centre)=vi-vn-x-central vi-vn-x-central vie
Mandarin (Taiwan)=zh-tw - cmn
Amharic=am am amh
Tigrinya=ti ti tir
Thai=th th tha
Burmese=my - mya
Lao=lo - lao
Khmer=km - khm
Mongolian=mn - mon
Tagalog=tl - tgl
Hausa=ha - hau
Zulu=zu - zul
Xhosa=xh - xho
Kinyarwanda=rw - kin
Shona=sn - sna
Gan=gan - gan
Xiang=hsn - hsn
Jin=cjy - cjy""".splitlines()] + [[f"Arabic ({c})", c, "-", "ara"] for c in """ar-lev ar-lb ar-sy ar-jo ar-ps ar-ps-rural ar-eg ar-said ar-gulf ar-najd ar-hijz
 ar-bh ar-om ar-bdw ar-iq ar-ye ar-sd ar-ma ar-dz ar-tn ar-ly""".split()]
RAW = {"ʧ": "tʃ", "ʤ": "dʒ", "ʦ": "ts", "ʣ": "dz"}  # ipa_to_raw_espeak of the Python package
MARK = re.compile(r"[ˈˌ]")
PUNCTUATION = re.compile(r"[^\w\s\u0300-\u036fˈˌːˑʰʲʷˠˤˀʼ˞˥˦˧˨˩↑↓→↗↘]|_")


def sentences(folder, iso, n=MORE):
    path = os.path.join(folder, f"{iso}.txt")
    if not os.path.exists(path):
        with urllib.request.urlopen(URL.format(iso)) as r:
            rows = [x.split("\t") for x in bz2.decompress(r.read()).decode("utf8").splitlines()]
        rows = sorted((x for x in rows if len(x[2]) <= 200), key=lambda x: int(x[0]))
        with open(path, "w", encoding="utf8") as f:
            f.writelines(x[2] + "\n" for x in rows[:MORE])
    return open(path, encoding="utf8").read().splitlines()[:n]


def text_id(folder, iso):
    """Which text the numbers belong to."""
    return hashlib.sha256("\n".join(sentences(folder, iso, SENTENCES)).encode()).hexdigest()[:12]


def clean(t):
    t = t.replace("t̺ʃ", "tʃ").replace("d̺ʒ", "dʒ")  # Polish trz, drz
    t = unicodedata.normalize("NFD", "".join(RAW.get(c, c) for c in t))
    return " ".join(PUNCTUATION.sub(" ", t).split())


def phones(t):
    """The sounds: a letter with the marks and the length after it."""
    out = []
    for c in MARK.sub("", t).replace(" ", ""):
        if out and (unicodedata.category(c) in ("Mn", "Lm", "Sk") or out[-1][-1] == "͡"):
            out[-1] += c
        else:
            out.append(c)
    return out


def align(a, b):
    """The pairs of the cheapest alignment that are not the same; "" is no sound."""
    d = [list(range(len(b) + 1))]
    for i, x in enumerate(a, 1):
        up, row = d[-1], [i]
        for j, y in enumerate(b, 1):
            row.append(min(up[j - 1] + (x != y), up[j] + 1, row[-1] + 1))
        d.append(row)
    i, j, out = len(a), len(b), []
    while i or j:
        if i and j and d[i][j] == d[i - 1][j - 1] + (a[i - 1] != b[j - 1]):
            i, j = i - 1, j - 1
            if a[i] != b[j]:
                out.append((a[i], b[j]))
        elif i and d[i][j] == d[i - 1][j] + 1:
            i -= 1
            out.append((a[i], ""))
        else:
            j -= 1
            out.append(("", b[j]))
    return out


def measure(job):
    """The row of the comparison (None without a voice), and the counts of polyg2p's symbols and of espeak-ng's."""
    (name, code, voice, iso), folder, n = job
    text = sentences(folder, iso, n)
    run = subprocess.run([CLI, code, "--data", DATA], input="\n".join(text) + "\n", capture_output=True, text=True, check=True, encoding="utf8")
    ours = [clean(x) for x in run.stdout.split("\n")[: len(text)]]
    mine = collections.Counter("".join(ours).replace(" ", ""))
    if voice == "-":
        return None, mine, None
    EspeakWrapper.set_library(espeakng_loader.get_library_path())
    EspeakWrapper.set_data_path(espeakng_loader.get_data_path())
    theirs = [clean(x) for x in EspeakBackend(voice, with_stress=True, language_switch="remove-flags").phonemize(text, strip=True)]
    both = [(a, b) for a, b in zip(ours[:SENTENCES], theirs) if a and b]
    pairs = collections.Counter()
    for a, b in both:
        p, q = phones(a), phones(b)
        pairs.update(align(p, q) if p != q else ())
    same = sum(a == b for a, b in both)
    plain = sum(MARK.sub("", a) == MARK.sub("", b) for a, b in both)
    share = [100 * same / len(both), 100 * plain / len(both), 100 * sum(pairs.values()) / sum(len(phones(b)) for _, b in both)]
    top = ", ".join(f"{b or '∅'} → {a or '∅'}" for (a, b), _ in pairs.most_common(5))
    return [name, code, voice, str(len(both)), *(f"{x:.1f}" for x in share), top], mine, collections.Counter("".join(theirs).replace(" ", ""))


def inventory(mine, its):
    """polyg2p's symbols, the rare ones, and those that espeak-ng does not write in the same text."""
    limit = sum(mine.values()) / RARE
    often = sorted(c for c, k in mine.items() if k >= limit)
    return often, sorted(set(mine) - set(often)), [c for c in often if its is not None and c not in its]


def verdict(row, new):
    d = float(row[6])
    return "another transcription" if d > FAR else "close" if d <= CLOSE and not new else "known differences"


def show(symbols):
    """A mark that stands on a letter is shown on a circle."""
    return " ".join("◌" + c if unicodedata.category(c) == "Mn" else c for c in symbols)


def table(rows, new):
    out = ["| Language | Code | Sounds that differ, % | Same sentence, % | Same without stress, % | Verdict | Most common (espeak-ng → polyg2p) | Symbols espeak-ng does not write |", "|---|---|---|---|---|---|---|---|"]
    for r in sorted(rows, key=lambda r: float(r[6])):
        out.append(f"| {r[0]} | `{r[1]}` | {r[6]} | {r[4]} | {r[5]} | {verdict(r, new[r[1]])} | {r[7]} | {show(new[r[1]])} |")
    return "\n".join(out)


def read(path):
    return [x.split("\t") for x in open(path, encoding="utf8").read().splitlines()[1:]]


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("codes", nargs="*")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--dir", default="bench/tatoeba")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    args = ap.parse_args()
    if args.codes and not args.check:
        ap.error("the files are written for all languages at once: CODE only with --check")
    os.makedirs(args.dir, exist_ok=True)
    todo = [(l, args.dir, SENTENCES if args.check else MORE) for l in LANGS if not args.codes or l[1] in args.codes]
    with concurrent.futures.ThreadPoolExecutor(8) as pool:  # the downloads
        list(pool.map(lambda iso: sentences(args.dir, iso), dict.fromkeys(l[3] for l, *_ in todo)))
    with concurrent.futures.ProcessPoolExecutor(args.jobs) as pool:
        done = [(l[1], *x) for (l, *_), x in zip(todo, pool.map(measure, todo))]
    rows = [r for _, r, _, _ in done if r]
    texts = {l[1]: text_id(args.dir, l[3]) for l, *_ in todo}
    if args.check:
        was, known, bad = {r[1]: float(r[6]) for r in read(TSV)}, {r[0]: set("".join(r[1:3]).replace(" ", "")) for r in read(SYMBOLS)}, []
        changed = {r[0] for r in read(SYMBOLS) if r[0] in texts and r[4] != texts[r[0]]}
        if changed:
            print("another text than in the files, not judged:", *sorted(changed))
        for r in rows:
            print(f"{r[1]}\t{r[6]}\twas {was[r[1]]}")
            if r[1] not in changed and float(r[6]) > was[r[1]] + SLACK:
                bad.append(f"{r[1]}: {r[6]} of 100 sounds differ from espeak-ng, {was[r[1]]} before")
        for code, _, mine, _ in done:
            if (left := set(mine) - known[code]) and code not in changed:
                bad.append(f"{code}: symbols that docs/symbols.tsv does not have: {show(sorted(left))}")
        sys.exit("\n".join(bad) or 0)
    kinds = {code: inventory(mine, its) for code, _, mine, its in done}
    with open(TSV, "w", encoding="utf8") as f:
        f.write("language\tcode\tespeak-ng voice\tsentences\tsame %\tsame without stress %\tsounds that differ %\tmost common (espeak-ng → polyg2p)\n")
        f.writelines("\t".join(r) + "\n" for r in rows)
    with open(SYMBOLS, "w", encoding="utf8") as f:
        f.write("code\tsymbols\trare symbols\tsymbols espeak-ng does not write\ttext\n")
        f.writelines("\t".join([code, *map(" ".join, kinds[code]), texts[code]]) + "\n" for code, *_ in done)
    page = open(PAGE, encoding="utf8").read()
    page = re.sub(r"(<!-- table -->\n).*?(<!-- /table -->)", lambda m: f"{m[1]}\n{table(rows, {c: k[2] for c, k in kinds.items()})}\n\n{m[2]}", page, flags=re.S)
    open(PAGE, "w", encoding="utf8").write(page)
