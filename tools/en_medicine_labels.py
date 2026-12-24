"""Reads the pronunciations printed on US drug labels, for tools/en_medicine.py: capitals (wee-GOH-vee) and marks (a tor″ va stat′ in).

usage: en_medicine_labels.py read DIR LABEL.json.zip...   one DIR/*.jsonl.gz for every archive; archives that have one are skipped, so the
                                                          run can be stopped at any time and started again
       en_medicine_labels.py pairs DIR > pairs.tsv        name, respelling, number of makers, of these with an NDA or BLA
       en_medicine_labels.py test                         tools/en_medicine_cases.tsv

`read` streams the archives label by label and keeps the brackets that may be a respelling with the words before them, the application number and
the companies. Everything that needs judgement is in `pairs`, which takes seconds.

In the labels with marks ″ is the second stress and ′ the main one, printed behind the syllable, with spaces for the syllables and for the words;
one mark alone is the main stress. The output has one form for all: a-tor"-va-stat'-in.
"""
import collections, functools, glob, gzip, json, os, re, sys, zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from en_medicine import plain, skeleton
from en_medicine import fits as fits_slowly

HYPHENS = "-‐‑‒–—−·•‧∙"
SINGLE, DOUBLE = "'′’´‘`ʹʼˊˈ", "\"″”“˝ʺ‟„"
CANDIDATE = re.compile(rb"[(\[]((?:[A-Za-z \-'\"`.\x80-\xff]|\\u[0-9a-f]{4}|\\\"|&#?\w+;){4,120})[)\]]")
COMPANY = re.compile(rb"\b(?i:(Manufactured|Mfd\.?|Mfg\.?|Made|Marketed|Distributed)( and [A-Za-z]+)? (for|by))\b[: ]*([A-Z][^,;:<(\"\\]{2,50})")
RELABELER = re.compile(r"(?i)repack|prepack|relabel|a-s medication|nucare|proficient rx|preferred pharm|direct.?rx|pd-rx|quality care|physicians total|st\.? mary|"
                       r"cardinal health|aphena|northwind|coupler|qpharma|medsource|lake erie|unit dose serv|avkare|avpak|american health pack|golden state|"
                       r"major pharm|ncs health|vangard|aidarex|rebel dist|blenheim|denton pharma|henry schein|mckesson|marlex|advanced rx|asclemed|"
                       r"enovachem|harkins|contract pharmacy|stat ?rx|dispensing sol|altura|clinical sol|quallent|redpharm|carilion|liberty pharm|"
                       r"legacy pharm|medvantx|readymeds|safecor|precision dose|atlantic biolog|nostrum")
SMALL = {"and", "with"}
SALTS = """calcium sodium potassium hydrochloride hydrobromide acetate maleate mesylate besylate succinate tartrate fumarate citrate phosphate
           sulfate tablets capsules""".split()  # often spelled behind a name that is printed without them


# --- archives -> candidates

def candidates(lines):
    """one record for every label of an openFDA label file (its lines)"""
    rec = None
    for raw in lines:
        if raw.startswith(b"    {"):
            rec = {"app": [], "maker": [], "by": [], "c": []}
            keep, field = True, b""
        elif rec is None:
            continue
        elif raw.startswith(b"    }"):
            if rec["c"]:
                rec["c"] = [list(x) for x in dict.fromkeys(map(tuple, rec["c"]))]
                rec["by"] = list(dict.fromkeys(rec["by"]))
                yield rec
            rec = None
        elif raw.startswith(b'      "'):
            field = raw[7:raw.find(b'"', 7)]
            keep = not field.endswith(b"_table")
            if field == b"effective_time":
                rec["date"] = raw.split(b'"')[3].decode()
            elif field == b"id":
                rec["id"] = raw.split(b'"')[3].decode()
        elif field == b"openfda":
            if raw.startswith(b'        "'):
                inner = raw[9:raw.find(b'"', 9)]
            elif raw.startswith(b'          "') and inner in (b"application_number", b"manufacturer_name"):
                rec["app" if inner[:1] == b"a" else "maker"].append(json.loads(raw.strip().rstrip(b",")))
        elif keep:
            for m in CANDIDATE.finditer(raw):
                b = plain(m[1]).strip()
                if looks_printed(b):
                    rec["c"].append((plain(raw[max(0, m.start() - 160):m.start()])[-110:], b))
            for m in COMPANY.finditer(raw):
                rec["by"].append((m[3].lower() + b" " + m[4]).decode("utf8", "replace").strip())


OTHER = re.compile(r"(?i)child.pugh|\bclass\b|\bstudy\b|\btrial\b|\btablets?\b")
SAY = re.compile(r"^\W*(?:(?:pronounced|pronunciation|say|sounds like)(?: as)?[:, ]*)", re.I)


def looks_printed(b):
    """marks behind letters, or syllables with hyphens or capitals; nine letters at most in a syllable"""
    b = SAY.sub("", b)
    if OTHER.search(b) or not re.search(f"[A-Za-z] ?[{SINGLE}{DOUBLE}]|[A-Za-z] ?[{HYPHENS}.] ?[A-Za-z]|[A-Z]{{2}}", b) or re.search("[0-9;,&]", b):
        return False
    w = re.findall("[A-Za-z]+", b)
    return 2 <= len(w) <= 24 and max(map(len, w)) <= 9


def read(folder, paths):
    os.makedirs(folder, exist_ok=True)
    for p in paths:
        out = os.path.join(folder, os.path.basename(p).split(".")[0] + ".jsonl.gz")
        if os.path.exists(out):
            continue
        n = 0
        with zipfile.ZipFile(p) as z, z.open(z.namelist()[0]) as fh, gzip.open(out + ".part", "wt", encoding="utf8") as o:
            for rec in candidates(fh):
                # (two \\u escapes that make one character are read apart; a half alone becomes the replacement character)
                line = json.dumps(rec, ensure_ascii=False).encode("utf-16", "surrogatepass").decode("utf-16", "replace")
                o.write(line + "\n")
                n += 1
        os.replace(out + ".part", out)
        print(os.path.basename(p), n, "labels with a candidate", file=sys.stderr, flush=True)


# --- candidates -> name, respelling

def syllables(b):
    """[(letters, mark)], and the places between them where a word may end"""
    b = SAY.sub("", b).strip()
    if b[:1] in SINGLE + DOUBLE and b[-1:] in SINGLE + DOUBLE:
        b = b[1:-1].strip()  # the whole respelling in quotation marks
    b = re.sub(f"[{SINGLE}]", "'", re.sub(f"[{DOUBLE}]", '"', b))
    b = re.sub("' ?'", '"', b)
    b = re.sub(f" ?[{HYPHENS}] ?", "-", b).strip("-. ")
    # a mark belongs to the syllable before it; only when no mark stands directly behind letters are they printed in front
    front = not re.search(r"[A-Za-z]['\"]|['\"]( |$)", b)
    units, ends, pending = [], [], ""
    for t in re.findall(r"[A-Za-z]+|['\"]| |-|\.", b):
        if t in "'\"":
            if front:
                pending = t
            elif units and not units[-1][1]:
                units[-1] = (units[-1][0], t)
        elif t[0].isalpha():
            units.append((t, pending))
            pending = ""
        elif t == " " and units:
            ends.append(len(units))
    if "-" not in b and "." not in b:
        ends = range(1, len(units))
    return units, set(ends) | {len(units)}


def write(units):
    return "-".join(a + m for a, m in units)


@functools.lru_cache(1 << 18)
def fits(name, printed):
    a, b = len(skeleton(name)), len(skeleton(printed))
    return fits_slowly(name, printed) if min(a, b) * 2 >= 0.7 * (a + b) else 0  # the lengths alone keep it under 0.7


@functools.lru_cache(1 << 18)
def align(before, bracket):
    """[(name, respelling)]: the words before the bracket that its syllables spell, in their order"""
    if OTHER.search(bracket):
        return []
    words = re.findall(r"[a-z][a-z'-]*", re.sub("[®™]", " ", before).lower())[-10:]
    units, ends = syllables(bracket)
    if not units or not words:
        return []
    known = len(words)
    words += SALTS
    best = {}

    def go(i, j):
        """the best (score, words) for the syllables from i on and the words from j on"""
        if i == len(units):
            return 0, ()
        if j == len(words):
            return -sum(len(a) for a, _ in units[i:]) / 2, ()  # a word that the text before the bracket does not have
        if (i, j) not in best:
            r = []
            if units[i][0].lower() in SMALL:
                r.append(go(i + 1, j))
            most = len(re.findall("[aeiouy]", words[j])) + 1  # syllables: not the next word too (roe soo″ va stat′ in kal″ see um)
            for k in range(i + 1, min(len(units), i + most) + 1):
                if k < len(units) and (units[k - 1][0].lower(), units[k][0].lower()) == ("hye", "droe"):
                    continue  # hydrochloride begins here
                if k in ends and len(words[j]) > 2:
                    s = write(units[i:k])
                    f = fits(words[j], s)
                    if f >= 0.7:
                        a, b = go(k, j + 1)
                        r.append((a + (2 * f - 1) * sum(len(x) for x, _ in units[i:k]), ((words[j], s),) * (j < known) + b))
            best[i, j] = max(r + [go(i, j + 1)], key=lambda x: x[0])
        return best[i, j]

    score, found = go(0, 0)
    return [(n, s) for n, s in found if "-" in s or "'" in s] if score > 0 else []


# --- name, respelling -> makers

def owner(rec):
    """keys of the company behind a label: the number of the application, and the company that made it (not who packed it again)"""
    keys = ["app " + a for a in rec["app"]]
    by = [c for c in rec["by"] if not RELABELER.search(c)]
    by.sort(key=lambda c: not c.startswith("for "))
    names = [c.split(" ", 1)[1] for c in by[:1]] or [m for m in rec["maker"] if not RELABELER.search(m)][:1]
    return keys + ["co " + " ".join(re.sub("[^a-z ]", "", n.lower()).split()[:2]) for n in names]


def makers(labels):
    """[(keys, prints)] of the labels of one name -> {print: set of makers}; labels that share a key are of one maker"""
    root = {}

    def find(x):
        while root.setdefault(x, x) != x:
            x = root[x]
        return x

    for keys, _ in labels:
        for k in keys[1:]:
            root[find(k)] = find(keys[0])
    out = collections.defaultdict(set)
    for keys, prints in labels:
        for p in prints:
            out[p].add(find(keys[0]) if keys else "?")  # labels that name no maker count as one
    for p, s in out.items():
        if len(s) > 1:
            s.discard("?")
    return out


def pairs(folder):
    labels = collections.defaultdict(list)
    original = collections.defaultdict(set)
    for path in sorted(glob.glob(os.path.join(folder, "*.jsonl.gz"))):
        for line in gzip.open(path, "rt", encoding="utf8"):
            rec = json.loads(line)
            keys, d = owner(rec), collections.defaultdict(set)
            for before, b in rec["c"]:
                for n, s in align(before, b):
                    d[n].add(s)
            for n, prints in d.items():
                labels[n].append((keys, prints))
                if any(a[:3] in ("NDA", "BLA") for a in rec["app"]):
                    original[n] |= prints
    for n in sorted(labels):
        for p, s in sorted(makers(labels[n]).items()):
            print(n, p, len(s), int(p in original[n]), sep="\t")


def test():
    bad = n = 0
    # two copies of one text by companies that pack it again, the label they copied, another maker, a label without any name
    copy = ["app ANDA1", "co apotex corp"]
    count = makers([(["app ANDA1"], {"a"}), (copy, {"a"}), (["co apotex corp"], {"a"}), (["app ANDA2"], {"a", "b"}), ([], {"a", "c"})])
    if {p: len(s) for p, s in count.items()} != {"a": 2, "b": 1, "c": 1}:
        bad += 1
        print("makers:", dict(count))
    for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "en_medicine_cases.tsv"), encoding="utf8"):
        if l[0] == "#":
            continue
        before, b, want = l.rstrip("\n").split("\t")
        got = " ".join("=".join(x) for x in align(before, b))
        n += 1
        if got != want:
            bad += 1
            print(f"{before} ({b}): {got}, not {want}")
    print(n, "cases,", bad, "wrong")
    return bad


if __name__ == "__main__":
    if sys.argv[1:2] == ["read"] and len(sys.argv) > 3:
        read(sys.argv[2], sys.argv[3:])
    elif sys.argv[1:2] == ["pairs"] and len(sys.argv) == 3:
        pairs(sys.argv[2])
    elif sys.argv[1:] == ["test"]:
        sys.exit(bool(test()))
    else:
        sys.exit(__doc__)
