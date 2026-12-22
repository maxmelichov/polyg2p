"""Labels for words that have no gold sentences (round 4): part-of-speech taggers that must agree.

step `tag`:   write the Penn tag of every target token with one tagger. KIND = sm | trf (spaCy en_core_web_sm / en_core_web_trf) or nltk
              (averaged perceptron on spaCy's tokens). One tag per line, '-' = target not found.
step `label`: IN.jsonl + the tag files (same order) -> OUT_train.jsonl / OUT_heldout.jsonl in the pool format of train_homograph3.py. A record
              is kept when the first two taggers name the same reading's class and every further tagger names it too or names no reading
              at all. The class of a reading is the table's class column; words whose readings share a class are refused.
              At most --cap per word, a floor of 15% for each reading, sentence-initial records first; every 20th kept record is held out.
              Target probability of the agreed reading: 0.97.
usage: homograph_tag_label.py tag KIND IN.jsonl OUT.tsv
       homograph_tag_label.py label IN.jsonl OUT_PREFIX TAGS1 TAGS2 [TAGS3 ...] [--cap 3000]
"""
import collections, json, os, random, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
TAGCLS = {"NN": "N", "NNS": "N", "NNP": "N", "NNPS": "N", "JJ": "A", "JJR": "A", "JJS": "A", "VB": "V", "VBP": "V", "VBZ": "V", "VBD": "V", "VBN": "V"}


def tag(kind, inp, out):
    recs = [json.loads(l) for l in open(inp, encoding="utf8")]
    at = [len(r["s"].encode("utf8")[: r["a"]].decode("utf8")) for r in recs]
    import spacy
    if kind == "nltk":
        from nltk.tag.perceptron import PerceptronTagger
        nlp, pt = spacy.blank("en"), PerceptronTagger()
    else:
        if kind == "trf":
            spacy.require_gpu()
        nlp = spacy.load("en_core_web_" + kind, disable=["ner", "parser", "lemmatizer"])
    order = sorted(range(len(recs)), key=lambda i: len(recs[i]["s"])) if kind == "trf" else list(range(len(recs)))
    tags, t0 = ["-"] * len(recs), time.time()
    for n, (i, doc) in enumerate(zip(order, nlp.pipe((recs[i]["s"] for i in order), batch_size=128 if kind == "trf" else 512))):
        k = next((k for k, t in enumerate(doc) if t.idx <= at[i] < t.idx + len(t.text)), None)
        if k is not None:
            tags[i] = pt.tag([t.text for t in doc])[k][1] if kind == "nltk" else doc[k].tag_
        if n and n % 20000 == 0:
            print(f"{n}/{len(recs)} [{time.time() - t0:.0f}s]", flush=True)
    with open(out, "w") as f:
        f.write("\n".join(tags) + "\n")


def load_table():
    rows = collections.defaultdict(list)
    table = [l.rstrip("\n").split("\t") for l in open(os.path.join(HERE, "..", "data", "en_homograph.tsv"), encoding="utf8") if l.strip() and l[0] != "#"]
    for i, r in enumerate(table):
        rows[r[0]].append(i)
    return table, rows


def pick(table, rows, tags):
    """table row the taggers agree on, or None"""
    r = [next((i for i in rows if TAGCLS.get(t) in table[i][2].split(",")), None) for t in tags]
    return r[0] if r[0] is not None and r[0] == r[1] and all(x in (None, r[0]) for x in r[2:]) else None


def label(inp, out, files, cap):
    table, rows = load_table()
    recs = [json.loads(l) for l in open(inp, encoding="utf8")]
    tags = list(zip(*([l.strip() for l in open(f)] for f in files)))
    assert len(tags) == len(recs)
    by = collections.defaultdict(lambda: collections.defaultdict(list)); seen = collections.Counter()
    for o, t in zip(recs, tags):
        w = o["word"]; cl = [set(table[i][2].split(",")) for i in rows[w]]
        assert len(cl) == 2 and not cl[0] & cl[1], w
        seen[w] += 1; r = pick(table, rows[w], t)
        if r is not None:
            o["rows"] = rows[w]; o["p"] = [0.97 if i == r else 0.03 for i in rows[w]]; by[w][r].append(o)
    rnd = random.Random(0); tr, ho = [], []
    with open(out + "_counts.tsv", "w") as f:
        f.write("word\tseen\t" + "agreed first\tagreed second\tkept first\tkept second\n")
        for w in sorted(seen):
            a = [by[w][i] for i in rows[w]]; n = [len(x) for x in a]
            small = 0 if n[0] <= n[1] else 1
            take = [0, 0]; take[small] = min(n[small], max(int(0.15 * cap), round(cap * n[small] / max(1, sum(n))))); take[1 - small] = min(n[1 - small], cap - take[small])
            for x, k in zip(a, take):
                rnd.shuffle(x); x.sort(key=lambda o: not o["init"]); x = x[:k]; rnd.shuffle(x)
                ho += x[::20] if len(x) >= 60 else []; tr += [o for j, o in enumerate(x) if j % 20 or len(x) < 60]
            f.write(f"{w}\t{seen[w]}\t{n[0]}\t{n[1]}\t{take[0]}\t{take[1]}\n")
    for name, x in (("_train.jsonl", tr), ("_heldout.jsonl", ho)):
        with open(out + name, "w", encoding="utf8") as f:
            for o in x:
                f.write(json.dumps({k: o[k] for k in ("s", "a", "b", "word", "init", "rows", "p", "src")}, ensure_ascii=False) + "\n")
    print(f"train {len(tr)} heldout {len(ho)}; initial {sum(o['init'] for o in tr)}")


if __name__ == "__main__":
    a = sys.argv[1:]
    cap = int(a.pop(a.index("--cap") + 1)) if "--cap" in a else 3000
    a = [x for x in a if x != "--cap"]
    if a[0] == "tag":
        tag(*a[1:])
    else:
        label(a[1], a[2], a[3:], cap)
