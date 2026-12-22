"""Sentence pool for the shipped English heteronym model: permissively licensed text only.

Reads dolma-style .json.gz shards (truncated files are fine), Tatoeba's `id lang text` export (.bz2) or plain one-sentence-per-line
files, splits running text into sentences and keeps, per word of data/en_homograph.tsv and per source, a reservoir sample of the
sentences that hold it. A document whose metadata names a share-alike or non-commercial licence is skipped. A sentence that equals a
sentence of an evaluation set (--held FILE, one sentence per line), or shares an 8-word window with one, is dropped.

usage: homograph_clean_pool.py OUT.jsonl [--held FILE] SOURCE=PATH:CAP ...
Each output line: {"s", "a", "b" (byte offsets of the word), "word", "init", "src"}
"""
import bz2, collections, gzip, json, os, random, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
TOK = re.compile(r"(?<![A-Za-z'’])[A-Za-z]+(?![A-Za-z'’])")
SPLIT = re.compile(r"(?<=[.!?])[\"')\]”’]*\s+(?=[\"'(“‘]?[A-Z])")
WORD = re.compile(r"[a-z']+")


def docs(path):
    try:
        with gzip.open(path, "rt", encoding="utf8", errors="replace") as f:
            for l in f:
                try:
                    d = json.loads(l)
                except ValueError:
                    continue
                lic = str(d.get("metadata", "")).lower()
                if "share-alike" in lic or "sharealike" in lic or "by-sa" in lic or "by-nc" in lic or "noncommercial" in lic:
                    continue
                yield d.get("text") or ""
    except EOFError:
        return


def sentences(path):
    if path.endswith(".tsv.bz2"):
        for l in bz2.open(path, "rt", encoding="utf8"):
            x = l.rstrip("\n").split("\t")
            if len(x) >= 3:
                yield x[2]
    elif path.endswith(".json.gz"):
        for t in docs(path):
            for para in re.split(r"\n\s*\n|\n(?=[A-Z])", t):
                para = " ".join(para.split())
                if len(para) >= 20:
                    yield from SPLIT.split(para)
    else:
        for l in open(path, encoding="utf8", errors="replace"):
            yield l.rstrip("\n")


def main():
    out, a = sys.argv[1], sys.argv[2:]
    held, grams = set(), set()
    if a[0] == "--held":
        for l in open(a[1], encoding="utf8"):
            t = WORD.findall(l.lower())
            held.add(" ".join(t)); grams.update(tuple(t[i:i + 8]) for i in range(len(t) - 7))
        a = a[2:]
    tw = {l.split("\t")[0] for l in open(os.path.join(HERE, "..", "data", "en_homograph.tsv"), encoding="utf8") if not l.startswith("#") and l.strip()}
    rnd = random.Random(0)
    seen, n_leak = set(), 0
    with open(out, "w", encoding="utf8") as f:
        for spec in a:
            name, _, rest = spec.partition("=")
            path, _, cap = rest.rpartition(":")
            cap = int(cap); res, cnt = collections.defaultdict(list), collections.Counter()
            for s in sentences(path):
                s = s.strip()
                if not 3 <= s.count(" ") + 1 <= 45 or "\t" in s or sum(c.isalpha() or c == " " for c in s) < 0.8 * len(s):
                    continue
                hits = [(m.group().lower(), m.start(), m.end()) for m in TOK.finditer(s)]
                hits = [h for h in hits if h[0] in tw]
                if not hits:
                    continue
                key = hash(s.lower())
                if key in seen:
                    continue
                seen.add(key)
                t = WORD.findall(s.lower())
                if " ".join(t) in held or any(tuple(t[i:i + 8]) in grams for i in range(len(t) - 7)):
                    n_leak += 1
                    continue
                for w, x, y in hits:
                    cnt[w] += 1
                    k = len(res[w]) if len(res[w]) < cap else rnd.randrange(cnt[w])
                    if k < cap:
                        rec = {"s": s, "a": len(s[:x].encode()), "b": len(s[:y].encode()), "word": w, "init": not s[:x].strip("\"'“‘( "), "src": name}
                        if k == len(res[w]):
                            res[w].append(rec)
                        else:
                            res[w][k] = rec
            n = 0
            for w in sorted(res):
                for r in res[w]:
                    f.write(json.dumps(r, ensure_ascii=False) + "\n"); n += 1
            print(f"{name}: {sum(cnt.values())} occurrences of {len(cnt)} words, {n} kept, {n_leak} dropped as held-out so far", flush=True)


if __name__ == "__main__":
    main()
