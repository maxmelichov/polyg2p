"""Combine the tag of the marked word (homograph_clean_pos.py) and the sense score (homograph_clean_sense.py) into one reading.

`label(rec, tagline, sense)` -> reading name or None (unsure: the sentence is not used).
"""
import collections, os

HERE = os.path.dirname(os.path.abspath(__file__))
TABLE = collections.defaultdict(list)
for _l in open(os.path.join(HERE, "..", "data", "en_homograph.tsv"), encoding="utf8"):
    if _l.strip() and _l[0] != "#":
        _w, _r, _c, _p = _l.rstrip("\n").split("\t")
        TABLE[_w].append((_r, set(_c.split(",")), _p))
TAG = {"NN": "N", "NNS": "N", "NNP": "N NAME", "NNPS": "N NAME", "JJ": "A", "JJR": "A", "JJS": "A", "VB": "V", "VBP": "V", "VBZ": "V",
       "VBD": "PAST V", "VBN": "PAST V", "VBG": "V", "RB": "A", "AFX": "A"}
# words whose sense score decides alone, whatever the tag
SENSE = {"august", "axes", "bass", "bologna", "celtic", "jesus", "job", "mobile", "ravel", "reading", "rodeo", "row", "sake", "polish", "mate",
         "minute", "invalid", "moped", "blessed"}
CAP_ONLY = {("august", "name"), ("august", "month"), ("bologna", "city"), ("celtic", "sport"), ("jesus", "spanish"), ("job", "bible"), ("mobile", "city"), ("polish", "nationality"),
            ("ravel", "name"), ("reading", "town"), ("rodeo", "street")}


# a tag that names no reading of the word, or more than one
FIX = {("upset", "A"): "verb", ("diffuse", "N"): "adj", ("intrigue", "N"): "noun", ("correlate", "N"): "noun"}
SPANISH = {"garcia", "garcía", "torres", "navas", "montero", "luzardo", "cruz", "vega", "soto", "moreno", "romero", "reyes", "castillo", "ortega", "silva", "santos",
           "rivera", "vargas", "medina", "delgado", "herrera", "aguilar", "guerrero", "flores", "ramos", "malverde", "corona", "aguado", "molina", "mora", "luna"}
FISH = {"fishing", "fisherman", "fishermen", "caught", "catch", "lake", "river", "striped", "sea", "largemouth", "smallmouth", "trout", "grilled", "fillet", "pond", "angler", "bait", "hooked", "chilean", "swam", "swim", "swimming", "boat", "fish", "perch", "pike", "walleye"}
CLUB = {"football", "soccer", "glasgow", "club", "league", "coach", "fans", "match", "season", "boston", "basketball", "playoffs", "nba", "rangers", "goal", "midfielder", "striker", "cup"}


METAL = {"pipe", "pipes", "paint", "poisoning", "poisoned", "zinc", "copper", "mercury", "metal", "metals", "arsenic", "pencil", "toxic", "contaminated", "contamination", "cadmium",
         "gasoline", "petrol", "acid", "ore", "tin", "molten", "solder", "bullets", "leaded", "roofing"}
SMALL = {"crack", "cracks", "detail", "details", "difference", "differences", "amount", "amounts", "quantity", "quantities", "particle", "particles", "changes", "fraction", "traces",
         "variations", "portion", "proportion", "size", "inspection", "examination", "organisms", "creatures", "fragments", "holes", "droplets"}
AUX = {"will", "would", "can", "could", "should", "shall", "may", "might", "must", "did", "does", "do", "to", "didn't", "doesn't", "let", "help", "helped", "make", "made", "see", "saw", "watch", "have", "that", "if", "whether"}


def cue(word, left, right, cap, tag):
    """Readings that the words around the place decide: names, drinks and set phrases."""
    p, n = (left[-1] if left else ""), (right[0] if right else "")
    near = {x.lower() for x in left[-8:] + right[:8]}
    title = cap and p[:1].islower()
    if word == "aged" and (n[:1].isdigit() or n.lower() in {"between", "over", "under", "from", "about", "just", "only", "eighteen", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"}):
        return "past"
    if word == "tear":
        if n.lower() in {"gas", "gassed", "ducts", "duct", "gland", "glands", "drop", "drops", "stained", "stains", "jerker"}:
            return "cry"
        if [x.lower() for x in left[-2:]] == ["wear", "and"]:
            return "rip"
    if word == "lead":
        if tag[:2] == "NN" and near & METAL and p.lower() not in {"to", "will", "can"}:
            return "metal"
        if p.lower() in {"he", "she", "who"} and tag[:1] == "V" and not {x.lower() for x in left[-5:]} & AUX:
            return "metal"  # lead written for led
    if word == "row" and tag[:1] == "V":
        return "line"
    if word == "minute" and (tag == "JJ" or n.lower() in SMALL):
        return "tiny"
    if word == "blessed" and cap and n.lower() in {"virgin", "sacrament", "mother", "trinity", "saviour", "savior", "lady", "one", "mary"}:
        return "adj"
    if word == "sake":
        poss = p.lower().endswith(("'s", "’s", "s'", "s’")) or p.lower() in {"own", "my", "your", "his", "her", "its", "our", "their", "whose"}
        return "benefit" if poss or n.lower() == "of" and "for" in {x.lower() for x in left[-5:]} else "drink" if near & {"drink", "drank", "bottle", "cup", "rice", "beer", "wine", "warm", "hot", "sushi", "japanese", "brewery", "glass", "brewed"} else None
    if word == "rodeo" and n in ("Drive", "Dr"):
        return "street"
    if word == "jesus" and n[:1].isupper() and (n.lower().rstrip(".,") in SPANISH or n.lower().rstrip(".,").endswith(("ez", "éz"))):
        return "spanish"
    if word == "job" and title and (p == "of" or n.lower() in {"chapter", "answered", "replied"} or [x.lower() for x in left[-2:]] == ["book", "of"]):
        return "bible"
    if word == "reading" and title and p in {"in", "to", "from", "near", "at", "of", "for"} and not n[:1].isupper():
        return "town"
    if word == "mobile" and (near & {"alabama", "ala"} or title and p in {"in", "to", "from", "near", "at"} and not n[:1].isupper()):
        return "city"
    if word == "mobile" and near & {"crib", "cot", "ceiling", "calder", "hung", "hanging", "dangling", "sculpture"} and not near & {"phone", "phones"}:
        return "art"
    if word == "august" and cap and n[:1].isupper() and p.lower() not in {"in", "on", "of", "last", "next", "since", "until", "by", "late", "early", "mid", "this", "from", "to", "and", "july"} and not p[:1].isdigit() and n.isalpha():
        return "name"
    if word == "august" and cap and (n[:1].isdigit() or p[:1].isdigit() or p.lower() in {"in", "since", "until", "late", "early", "last", "next"}):
        return "month"
    if word == "bass" and not cap and near & FISH and not near & {"guitar", "drums", "player", "drum", "piano", "vocals", "band"}:
        return "fish"
    if word == "celtic" and cap and near & CLUB and not near & {"music", "language", "languages", "culture", "tribes", "mythology", "irish", "welsh"}:
        return "sport"
    return None


def by_tag(word, tag):
    for c in TAG.get(tag, "").split():
        if (word, c) in FIX:
            return FIX[word, c]
        m = [r for r in TABLE[word] if c in r[1]]
        if m:
            return m[0][0] if len(m) == 1 else None
    return None


def used(rec, tag):
    raw = rec["s"].encode()
    left, right = raw[:rec["a"]].decode().lower().split(), raw[rec["b"]:].decode().lower().split()
    if not right or right[0] != "to":
        return "verb"
    prev = [w for w in left[-2:] if w.isalpha()]
    be = {"is", "are", "was", "were", "be", "been", "being", "am"}
    if any(w in be for w in prev) and not any(w in ("get", "got", "getting", "so", "quite", "not", "never", "more") for w in prev):
        if len(right) > 1 and (right[1].endswith("ing") or right[1] in ("the", "a", "an", "it", "this", "that", "these", "those", "my", "his", "her", "their", "our", "your", "such", "being", "having", "seeing")):
            return "habit"
        return "verb"
    return "habit"


def label(rec, tagline, sense, margin=1.0):
    w, tag = rec["word"], tagline[0].strip()
    cap = rec["s"].encode()[rec["a"]:rec["a"] + 1].decode("latin1").isupper()
    if w == "used":
        return used(rec, tag)
    raw = rec["s"].encode()
    strip = lambda x: [y for y in (z.strip("\"“”()[],.;:!?") for z in x.split()) if y]
    c = cue(w, strip(raw[:rec["a"]].decode()), strip(raw[rec["b"]:].decode()), cap, tag)
    if c:
        return c
    if sense and (w in SENSE or tag[:1] in "NV"):
        r, m = sense
        if (w, r) in CAP_ONLY and not cap:
            r = next(x[0] for x in reversed(TABLE[w]) if (w, x[0]) not in CAP_ONLY)
        if w in ("read", "reread", "misread"):
            t = by_tag(w, tag)
            return r if t == r or m >= 2 * margin else None
        return r if m >= margin else None
    if w in SENSE or w in ("read", "reread", "misread"):
        return None
    return by_tag(w, tag)
