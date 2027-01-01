# /// script
# requires-python = ">=3.9"
# dependencies = ["phonemizer", "espeakng-loader", "wordfreq[cjk]", "epitran", "gruut[ar,cs,de,es,fr,it,lb,nl,pt,ru,sv,sw]", "pygoruut", "misaki[en]", "g2p-en"]
# ///
"""Every table of accuracy and speed in docs/built-in-languages.md and docs/benchmarks.md: polyg2p, espeak-ng, goruut, gruut, epitran, misaki and g2p_en on the
same words and the same sentences.

    benchmark.py words SYSTEM [CODE ...]    1. read the word lists; the answers go to $BENCH_DIR/SYSTEM.CODE.json, and words answered before are kept:
                                            delete the file after a change of the system or its variety
    benchmark.py speed SYSTEM [CODE ...]    2. sentences per second on $BENCH_DIR/sent/CODE.txt, added to $BENCH_DIR/speed.tsv; run under `taskset -c N`
    benchmark.py score                      3. all answers and times into docs/benchmarks.tsv, then the tables
    benchmark.py tables [--check]           4. write the tables from docs/benchmarks.tsv, or only say whether they are out of date
    benchmark.py list SYSTEM                the languages a system reads

A table stands between `<!-- NAME -->` and `<!-- /NAME -->` in the two files; the text around it is written by hand. The word lists (WikiPron) are read from
POLYG2P_SRC, the polyg2p programs from G2P_CLI and SPEED_CLI (examples/speed.rs). epitran needs flite's lex_lookup on the PATH for English, and gruut an
index on its dictionaries (docs/benchmarks.md, Speed)."""
import atexit
import collections
import functools
import json
import multiprocessing
import os
import re
import subprocess
import sys
import time
import unicodedata

from wide_fold import wide

if sys.argv[1:2] != ["tables"]:  # `tables` runs without the packages above
    import eval_acc

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(ROOT, "bindings", "python", "python", "polyg2p", "data")
TSV = os.path.join(ROOT, "docs", "benchmarks.tsv")
# languages with a frequency list of their own in wordfreq; for the others it silently takes a neighbour's
FREQ = set("ar bn bs bg ca zh hr cs da nl en fi fr de el hi hu id it ja ko lv lt mk ms nb pl pt ro ru sk sl es sv tl ta tr uk vi".split())
DOC = {"ar": "docs/arabic.md", "ru": "docs/russian.md"}
# in the order of the tables
NAMES = [x.split("=") for x in """English=en
Spanish=es
Italian=it
German=de
French=fr
Portuguese=pt
Dutch=nl
Swedish=sv
Norwegian Bokmål=nb
Danish=da
Afrikaans=af
Luxembourgish=lb
Catalan=ca
Romanian=ro
Latin=la
Greek=el
Albanian=sq
Russian=ru
Ukrainian=uk
Belarusian=be
Polish=pl
Czech=cs
Slovak=sk
Slovenian=sl
Croatian=hr
Serbian=sr
Macedonian=mk
Bulgarian=bg
Lithuanian=lt
Latvian=lv
Estonian=et
Finnish=fi
Hungarian=hu
Turkish=tr
Azerbaijani=az
Kazakh=kk
Uzbek=uz
Mongolian=mn
Georgian=ka
Armenian=hy
Arabic (MSA)=ar
Hindi=hi
Marathi=mr
Nepali=ne
Bengali=bn
Punjabi=pa
Gujarati=gu
Tamil=ta
Telugu=te
Kannada=kn
Malayalam=ml
Sinhala=si
Mandarin=zh
Cantonese=yue
Korean=ko
Vietnamese=vi
Indonesian=id
Malay=ms
Tagalog=tl
Swahili=sw
Hausa=ha
Zulu=zu
Xhosa=xh
Esperanto=eo""".splitlines()]
DIR = os.environ.get("BENCH_DIR", "bench")
TOP = 20000  # the most frequent words
SENTENCES, LIMIT = 20000, 5.0  # a system that is not through after LIMIT seconds is timed on what it has read
SYSTEMS = ["polyg2p", "espeak-ng", "goruut", "gruut", "epitran", "misaki", "g2p_en"]
GRUUT = dict(en="en-us", es="es-es", it="it-it", de="de-de", fr="fr-fr", pt="pt", nl="nl", sv="sv-se", cs="cs-cz", ru="ru-ru", ar="ar", sw="sw", lb="lb")
EPITRAN = dict(x.split("=") for x in """en=eng-Latn es=spa-Latn-eu it=ita-Latn de=deu-Latn fr=fra-Latn pt=por-Latn nl=nld-Latn sv=swe-Latn af=afr-Latn ca=cat-Latn
 ro=ron-Latn sq=sqi-Latn ru=rus-Cyrl uk=ukr-Cyrl pl=pol-Latn cs=ces-Latn sl=slv-Latn hr=hrv-Latn sr=srp-Cyrl lt=lit-Latn lv=lav-Latn et=est-Latn fi=fin-Latn
 hu=hun-Latn tr=tur-Latn az=aze-Latn kk=kaz-Cyrl uz=uzb-Latn mn=mon-Cyrl-bab ka=kat-Geor ar=ara-Arab hi=hin-Deva mr=mar-Deva ne=npi-Deva bn=ben-Beng pa=pan-Guru
 ta=tam-Taml te=tel-Telu kn=kan-Knda ml=mal-Mlym si=sin-Sinh ko=kor-Hang vi=vie-Latn id=ind-Latn ms=msa-Latn tl=tgl-Latn sw=swa-Latn ha=hau-Latn zu=zul-Latn
 xh=xho-Latn eo=epo-Latn""".split())
GORUUT = {c: c for c in """af ar az be bn zh cs da nl en eo fi fr de el gu ha hi hu id it kk ko lb mk ml ms mr mn ne pl pt pa ro ru sk es sw sv ta te tr uk vi zu hy bg
 ca hr et ka lv lt sr tl sq kn la si sl uz yue""".split()} | {"nb": "no", "en": "EnglishAmerican", "bn": "BengaliRahr"}  # the varieties of the reference
ARPA = dict(x.split("=") for x in """AA=ɑ AE=æ AH=ʌ AO=ɔ AW=aʊ AY=aɪ B=b CH=tʃ D=d DH=ð EH=ɛ ER=ɝ EY=eɪ F=f G=ɡ HH=h IH=ɪ IY=i JH=dʒ K=k L=l M=m N=n NG=ŋ OW=oʊ
 OY=ɔɪ P=p R=ɹ S=s SH=ʃ T=t TH=θ UH=ʊ UW=u V=v W=w Y=j Z=z ZH=ʒ""".split())
MISAKI = {"A": "eɪ", "I": "aɪ", "O": "oʊ", "W": "aʊ", "Y": "ɔɪ", "ᵊ": "ə", "T": "ɾ"}  # misaki's letters for the diphthongs


def languages(system):
    codes = [c for _, c in NAMES if c in eval_acc.GOLD]
    has = {"polyg2p": codes, "espeak-ng": eval_acc.ESPEAK, "goruut": GORUUT, "gruut": GRUUT, "epitran": EPITRAN}.get(system, ["en"])
    return [c for c in codes if c in has]


@functools.lru_cache(None)
def goruut():
    from pygoruut.pygoruut import Pygoruut

    for _ in range(20):
        try:
            g = Pygoruut(writeable_bin_dir=os.path.join(DIR, "goruut"))
        except RuntimeError:  # it takes a port at random, and that one was in use
            continue
        atexit.register(g.process.terminate)  # it leaves its server running
        return g
    sys.exit("goruut does not start")


def reader(system, code):
    """The function that reads one text."""
    if system == "goruut":
        g = goruut()
        return lambda t: str(g.phonemize(language=GORUUT[code], sentence=t))
    if system == "gruut":
        import gruut

        return lambda t: " ".join("".join(w.phonemes) for s in gruut.sentences(t, lang=GRUUT[code]) for w in s if w.phonemes)
    if system == "epitran":
        import epitran

        return epitran.Epitran(EPITRAN[code]).transliterate
    if system == "misaki":
        from misaki import en, espeak

        g = en.G2P(trf=False, british=False, fallback=espeak.EspeakFallback(british=False))
        return lambda t: "".join(MISAKI.get(c, c) for c in g(t)[0])
    if system == "g2p_en":
        from g2p_en import G2p

        g = G2p()
        return lambda t: "".join("ə" if p == "AH0" else "ɚ" if p == "ER0" else ARPA.get(p.rstrip("012"), " " if p == " " else "") for p in g(t))


def words_of(code):
    """The reference, every word of it, and the most frequent ones with their frequency."""
    gold = eval_acc.load_gold(code)
    every = {w: 1.0 for w in gold if all(c.isalpha() or c in "'’-·" or unicodedata.category(c) in ("Mn", "Mc") for c in w)}
    often = {}
    if code in FREQ:
        for w in eval_acc.top_n_list(code, TOP * 3):
            # the keys are case-sensitive (German nouns); a single capital is the name of the letter, not the word
            k = next((k for k in ((w, w.capitalize()) if len(w) > 1 else (w,)) if k in gold), None)
            if k and len(often) < TOP:
                often[k] = eval_acc.word_frequency(k.lower(), code)
    return gold, every, often if len(often) >= 500 else {}


def words(system, codes):
    for code in codes:
        _, every, often = words_of(code)
        path = os.path.join(DIR, f"{system}.{code}.json")
        done = json.load(open(path, encoding="utf8")) if os.path.exists(path) and system != "polyg2p" else {}
        todo = [w for w in dict.fromkeys([*every, *often]) if w not in done]
        if system == "polyg2p":
            out = eval_acc.ours(todo, code, DATA)
        elif system == "espeak-ng":
            out = eval_acc.espeak(todo, code)
        else:
            read, out = reader(system, code) if todo else None, []
            for w in todo:
                try:
                    out.append(read(w))
                except Exception:  # the system has no reading: counted as wrong
                    out.append("")
        assert len(out) == len(todo)
        done.update(zip(todo, out))
        with open(path + ".new", "w", encoding="utf8") as f:
            json.dump(done, f, ensure_ascii=False)
        os.replace(path + ".new", path)
        print(system, code, len(done), "new", len(todo), "empty", sum(not x.strip() for x in done.values()), flush=True)


def speed(system, codes):
    for code in codes:
        path = os.path.join(DIR, "sent", f"{code}.txt")
        if not os.path.exists(path):
            continue
        text = open(path, encoding="utf8").read().splitlines()[:SENTENCES]
        if len(text) < 200:
            continue
        if system == "polyg2p":
            t = subprocess.run([os.environ["SPEED_CLI"], DATA, f"{code}={path}"], capture_output=True, text=True, check=True).stdout
            rate = float(t.split()[1].rstrip("k")) * 1000
        else:
            if system == "espeak-ng":
                b = eval_acc.EspeakBackend(eval_acc.ESPEAK[code], with_stress=True, language_switch="remove-flags")
                read, step = (lambda t: b.phonemize(t, njobs=1)), 500  # its batch mode is the fast one
            else:
                one, step = reader(system, code), 1
                read = lambda t: one(t[0])
            read(["1"] if system == "espeak-ng" else [text[0]])
            n, start = 0, time.perf_counter()
            while n < len(text) and time.perf_counter() - start < LIMIT:
                read(text[n : n + step])
                n += step
            rate = min(n, len(text)) / (time.perf_counter() - start)
        with open(os.path.join(DIR, "speed.tsv"), "a", encoding="utf8") as f:
            f.write(f"{system}\t{code}\t{rate:.1f}\n")
        print(system, code, f"{rate:,.0f}/s", flush=True)


def rate(answers, wanted, fold):
    """Share of words read right, and wrong phones per phone of the reference, both in percent."""
    ok = tot = bad = phones = 0
    for w, (weight, gold) in wanted.items():
        p = fold(answers[w])
        best = 0 if p in gold else min(eval_acc.edit(p, g) for g in gold)
        ok += weight * (best == 0)
        tot += weight
        bad += weight * best
        phones += weight * min(map(len, gold))
    return 100 * ok / tot, 100 * bad / phones


def score_one(code):
    gold, every, often = words_of(code)
    answers = {x: json.load(open(p, encoding="utf8")) for x in SYSTEMS if os.path.exists(p := os.path.join(DIR, f"{x}.{code}.json"))}
    rows = []
    for part, weights in (("all", every), ("frequent", often)):
        for name, fold in (("own", lambda t: eval_acc.collapse(t, code)), ("coarse", wide)):
            wanted = {w: (x, {fold(g) for g in gold[w]}) for w, x in weights.items()}
            for x in answers if wanted else ():
                if name == "coarse" or code != "zh" or x == "polyg2p":  # the tones of Mandarin are written in too many ways for the finer fold
                    a, e = rate(answers[x], wanted, fold)
                    rows.append((code, part, name, x, len(wanted), f"{a:.1f}", f"{e:.1f}"))
    return rows


def score():
    codes = languages("polyg2p")
    with multiprocessing.Pool(int(os.environ.get("JOBS", "6"))) as pool:
        rows = sum(pool.map(score_one, codes, chunksize=1), [])
    times = collections.defaultdict(list)
    for line in open(os.path.join(DIR, "speed.tsv"), encoding="utf8"):
        x, code, r = line.split("\t")
        times[code, x].append(float(r))
    rows += [(c, "speed", "", x, len(v[-3:]), f"{max(v[-3:]):.0f}", "") for (c, x), v in sorted(times.items(), key=lambda t: codes.index(t[0][0])) if x in SYSTEMS]
    with open(TSV, "w", encoding="utf8") as f:
        f.write("code\tset\tfold\tsystem\twords or runs\tpercent right or sentences per second\twrong sounds per 100\n")
        f.writelines("\t".join(map(str, r)) + "\n" for r in rows)


def link(name, code):
    doc = DOC.get(code, f"docs/results/{code}.md")
    return f'<a href="{doc[len("docs/"):]}">{name}</a>' if os.path.exists(os.path.join(ROOT, doc)) else name


def short(rate):
    return f"{rate / 1000:.1f}k" if rate < 9950 else f"{rate / 1000:.0f}k"


def timed(v):
    return f"{v[1]:,.0f}" + (" †" if v[2] else "")


def remarks(cells):
    """The footnote of the speeds with a remark (`old, now N`) in the last column of the file."""
    now = [f"{int(v[2].split()[-1]):,} ({name})" for name, code in NAMES if (v := cells["speed", ""].get((code, "polyg2p"))) and v[2]]
    page = "results/da.md#a-model-for-the-words-the-lexicon-does-not-have-2027-01-01"
    return f"\n\n† Timed before the model of 2027-01-01. Now about {' and '.join(now)} sentences of Tatoeba per second, [timed on a laptop]({page})." if now else ""


def grid(cell, show, systems=SYSTEMS[:5]):
    """A row per language with two systems or more; the best cells of a row are bold."""
    out = ["| Language | Code | " + " | ".join(systems) + " |", "|---" * (len(systems) + 2) + "|"]
    for name, code in NAMES:
        row = {x: cell[code, x] for x in systems if (code, x) in cell}
        if len(row) > 1:
            # a speed with a remark is an old one: nothing is bold in its row
            old = show is timed and any(v[2] for v in row.values())
            top = None if old else max(v[1] for v in row.values())
            out.append(f"| {name} | `{code}` | " + " | ".join(("**%s**" if row[x][1] == top else "%s") % show(row[x]) if x in row else "" for x in systems) + " |")
    return "\n".join(out)


def whole(cells):
    """The table of docs/built-in-languages.md: every language, system, score and speed."""
    many = SYSTEMS[:5]
    groups = [("All words, % right", cells["all", "own"], "{:.1f}".format), ("Frequent words, % right", cells["frequent", "own"], "{:.1f}".format), ("Sentences per second", cells["speed", ""], short)]
    out = ["<table>", '<tr><th rowspan="2">Language</th><th rowspan="2">Code</th><th rowspan="2">Words</th>' + "".join(f'<th colspan="{len(many)}">{t}</th>' for t, _, _ in groups) + "</tr>"]
    out.append("<tr>" + "".join(f"<th>{x}</th>" for x in many) * len(groups) + "</tr>")
    for name, code in NAMES:
        line = f'<tr><td>{link(name, code)}</td><td><code>{code}</code></td><td align="right">{cells["all", "own"][code, "polyg2p"][0]:,}</td>'
        for _, cell, show in groups:
            row = {x: cell[code, x][1] for x in many if (code, x) in cell}
            for x in many:
                t = show(row[x]) if x in row else ""
                old = cell is cells["speed", ""] and any(cell[code, y][2] for y in row)
                t += " †" if old and t and cell[code, x][2] else ""
                line += '<td align="right">' + (f"<b>{t}</b>" if t and not old and len(row) > 1 and row[x] == max(row.values()) else t) + "</td>"
        out.append(line + "</tr>")
    return "\n".join(out + ["</table>"]) + remarks(cells)


def tables(check):
    cells = collections.defaultdict(dict)
    for line in list(open(TSV, encoding="utf8"))[1:]:
        code, part, fold, x, n, a, e = line.rstrip("\n").split("\t")
        cells[part, fold][code, x] = (int(n), float(a), e)
    right = lambda v: f"{v[1]:.1f}% ({v[2]})"

    def first(part, fold):
        rows = [[(x, v[1]) for (c, x), v in cells[part, fold].items() if c == code and x in SYSTEMS[:5]] for _, code in NAMES]
        rows = [dict(r) for r in rows if len(r) > 1]
        return f"{sum(r['polyg2p'] == max(r.values()) for r in rows)} of {len(rows)}"

    sets = [("all", "own"), ("frequent", "own"), ("all", "coarse"), ("frequent", "coarse")]
    english = ["| System | All words | Frequent words | All words, coarse fold | Frequent words, coarse fold | Sentences per second |", "|---|---|---|---|---|---|"]
    for x in SYSTEMS:
        v = [("**%s**" if cells[k]["en", x][1] == max(cells[k]["en", y][1] for y in SYSTEMS) else "%s") % right(cells[k]["en", x]) for k in sets]
        english.append(f"| {x} | " + " | ".join(v) + f" | {cells['speed', '']['en', x][1]:,.0f} |")
    blocks = {
        "every language": whole(cells),
        "english": "\n".join(english),
        "first places": f"| | The language's own fold | One coarse fold for all |\n|---|---|---|\n| All words | {first('all', 'own')} | {first('all', 'coarse')} |\n"
        f"| Frequent words | {first('frequent', 'own')} | {first('frequent', 'coarse')} |",
        "speed": grid(cells["speed", ""], timed) + remarks(cells),
        **{f"{p} words, {f} fold": grid(cells[p, f], right) for p, f in sets},
    }
    stale = []
    for name in ("docs/built-in-languages.md", "docs/benchmarks.md"):
        path = os.path.join(ROOT, name)
        old = text = open(path, encoding="utf8").read()
        for k, t in blocks.items():
            text = re.sub(rf"(<!-- {k} -->\n).*?(<!-- /{k} -->)", lambda m: f"{m[1]}\n{t}\n\n{m[2]}", text, flags=re.S)
        if name == "docs/built-in-languages.md":  # the counts of the rule files
            lang = open(os.path.join(ROOT, "docs", "languages.md"), encoding="utf8").read()
            n = {k: int(re.search(rf"## {k.capitalize()} \((\d+)\)", lang)[1]) for k in ("measured", "indicative", "unmeasured")}
            text = re.sub(r"\d+( more languages and scripts are plain-text files)", rf"{sum(n.values())}\1", text)
            text = re.sub(r"\d+( are measured on at\s)", rf"{n['measured']}\1", text)
            text = re.sub(r"\d+( have only a small or mixed reference, and )\d+( have none)", rf"{n['indicative']}\g<1>{n['unmeasured']}\2", text)
        if text != old:
            stale.append(name)
            if not check:
                open(path, "w", encoding="utf8").write(text)
    if check and stale:
        sys.exit(f"out of date: {', '.join(stale)}: uv run tools/benchmark.py tables")


if __name__ == "__main__":
    if sys.argv[1] == "tables":
        tables("--check" in sys.argv)
    elif sys.argv[1] == "score":
        score()
        tables(False)
    elif sys.argv[1] == "list":
        print(*languages(sys.argv[2]))
    else:
        {"words": words, "speed": speed}[sys.argv[1]](sys.argv[2], sys.argv[3:] or languages(sys.argv[2]))
