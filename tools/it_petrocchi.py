"""Stress and open e, o of Italian words from P. Petrocchi, Novo dizionàrio universale della lingua italiana (Milan 1887-1891; public
domain, the author died in 1902), as read from the plain text copies of the Internet Archive.

usage: it_petrocchi.py rows DIR G2P > data/it_petrocchi.tsv     G2P: a build with that table empty

DIR holds the text files (https://archive.org/download/ID/ID_djvu.txt) of novodizionarios00petrgoog, novodizionarioun01petruoft,
novodizionarioun02petruoft and nvodizionrio00petruoft. The dictionary prints an accent, in headwords and running text alike, on every
open e and o (pòrta, bène) and on the stressed vowel of most words not stressed on the last but one (spettàcolo). It leaves some of the
latter bare (genera, carceri), so a bare word says little of the stress and a bare e, o is closed only by silence.

`words(DIR)` gives word -> (stress, open, sure, copies): the number of vowel letters after the stressed one, whether a stressed e, o is printed open,
whether an accent said so, and how often the word was read. tools/it_stress_table.py counts them by ending. `rows` lists the words with a printed accent that polyg2p
reads otherwise: word, stress or -, o or -. Text recognition loses and invents accents: a word needs two copies (three for the vowel), and the
accent must stand on 60 % of them; words that wordfreq does not know are left out. Test words
are left out unless POLYG2P_COUNT=all, which makes the file that ships; the held-out build drops them from it (tools/count_tables.py).
"""
import collections, os, re, subprocess, sys, unicodedata

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from test_words import uncounted

BOOKS = ("novodizionarios00petrgoog", "novodizionarioun01petruoft", "novodizionarioun02petruoft", "nvodizionrio00petruoft")
VL = "aeiouàèéìòóùíú"
PLAIN = str.maketrans("àèéìòóùíú", "aeeioouiu")


def default(w):
    """the last but one vowel, glides left out, as a number of vowel letters from the end"""
    vp = [i for i, c in enumerate(w) if c in VL]
    syl = [p for p in vp if not (p + 1 < len(w) and w[p + 1] in VL and w[p] in "iu")]
    p = syl[-2] if len(syl) >= 2 else (syl or vp)[-1]
    return len(vp) - 1 - vp.index(p)


def words(folder):
    seen = collections.defaultdict(collections.Counter)
    for b in BOOKS:
        t = open(os.path.join(folder, b + ".txt"), encoding="utf8", errors="replace").read()
        for w in re.findall(r"(?<![\w'’.])[a-zàèéìòóù]{3,}(?![\w'’])", re.sub(r"-\s*\n\s*", "", t)):
            w = unicodedata.normalize("NFC", w)
            marks = [(i, c) for i, c in enumerate(w[:-1]) if c in "àèéìòóù"]
            if len(marks) < 2 and not uncounted(w.translate(PLAIN)):
                seen[w.translate(PLAIN)][marks[0] if marks else None] += 1
    out = {}
    for w, c in seen.items():
        n, vp = sum(c.values()), [i for i, x in enumerate(w) if x in VL]
        if n < 2 or len(vp) < 2:
            continue
        marked = n - c[None]
        if marked >= 0.6 * n:
            i, m = max((k for k in c if k), key=lambda k: c[k])
            is_open = sum(v for k, v in c.items() if k and k[0] == i and k[1] in "èò")
            out[w] = (len(vp) - 1 - vp.index(i), n >= 3 and is_open >= 0.6 * n, True, n)
        elif marked <= 0.15 * n:
            out[w] = (default(w), False, False, n)
    return out


def rows(folder, g2p):
    from wordfreq import zipf_frequency  # only to leave out what the text recognition made up

    ws = {w: x for w, x in words(folder).items() if x[2] and w[-1] in VL and not set("jkwxy") & set(w) and zipf_frequency(w, "it") > 2 and not re.search(r"(.)\1\1", w)}
    said = subprocess.run([g2p, "it"], input="\n".join(ws) + "\n", text=True, capture_output=True, check=True).stdout.split("\n")
    print("# Italian words whose accent in P. Petrocchi, Novo dizionàrio universale della lingua italiana (1887-1891, public domain) says another"
          " stress or another e, o than the rules and tables of polyg2p, by tools/it_petrocchi.py. word<TAB>vowel letters after the stressed one, or -<TAB>o: open e, o, or -")
    same = str.maketrans("ɪʊjwɛɔ", "iuiueo")
    for (w, (st, op, *_)), p in zip(ws.items(), said):
        # -mente and the like: the printed accent is the one of the first part (veramènte, còmodamente)
        if "ˈ" not in p or w.endswith("mente"):
            continue
        t = p[p.rindex("ˈ") + 1 :]
        k = re.search("[aeiouɛɔɪʊ]", t)
        # the letters i of gli, cia, scia are silent: compare the vowels, not their number
        vp = [i for i, x in enumerate(w) if x in VL]
        i = vp[len(vp) - 1 - st]
        tail = re.sub("(?<=[cg])i(?=[aeou])|(?<=gl)i(?=[aeou])|(?<=[gq])u(?=[aeiou])", "", w[i:])
        ours = re.sub("(?<=[ɡkq])w", "", t[k.start() :]).translate(same)
        moved = [x for x in ours if x in "aeiou"] != [x for x in tail if x in "aeiou"]
        closed = op and t[k.start()] in "eo"
        if moved or closed:
            print(f"{w}\t{st if moved else '-'}\t{'o' if op else '-'}")


if __name__ == "__main__":
    {"rows": rows}[sys.argv[1]](*sys.argv[2:])
