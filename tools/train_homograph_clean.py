"""Train the English heteronym model (`bag3`, tools/train_homograph3.py) on openly licensed text only.

Text: homograph_clean_pool.py (Tatoeba, CC BY news and videos, Project Gutenberg, US government documents, Common Voice prompts).
Labels: homograph_clean_pos.py + homograph_clean_sense.py, combined by homograph_clean_labels.py; plus the author-written seed sentences
(homograph_seed_en.tsv, _r3, _r4). No sentence and no label of a published heteronym set is used: those are the tests.

The add-on for the words the first network does not have is trained the same way on a pool of those words only (--pool-words --frames).

usage: train_homograph_clean.py POOL.jsonl POS.tsv SENSE.tsv --out DIR --data DATA_DIR [--held HELD.txt] [--dev DEV.jsonl] [--d 64] [--buckets 65536]
 DEV.jsonl: {"s","a","b","word","gold_row"} lines, for progress only.
"""
import argparse, collections, json, os, random, re, sys, time
import numpy as np
import torch

HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.join(HERE, "..")
sys.path.insert(0, HERE)
import train_homograph as T  # noqa: E402
import train_homograph3 as S  # noqa: E402
import homograph_clean_labels as L  # noqa: E402


WORD = re.compile(r"[a-z']+")


class Held:
    """The evaluation sentences: a sentence equal to one, or sharing an 8-word window with one, is not trained on (as in the pool script)."""

    def __init__(self, path):
        self.whole, self.grams = set(), set()
        for l in open(path, encoding="utf8") if path else ():
            t = WORD.findall(l.lower()); self.whole.add(" ".join(t)); self.grams.update(tuple(t[i:i + 8]) for i in range(len(t) - 7))

    def __contains__(self, s):
        t = WORD.findall(s.lower())
        return " ".join(t) in self.whole or any(tuple(t[i:i + 8]) in self.grams for i in range(len(t) - 7))


def seeds(row_of, held):
    """The author-written sentences as (sentence, byte start, byte end, row)."""
    out = []
    for f in ("homograph_seed_en.tsv", "homograph_seed_en_r3.tsv", "homograph_seed_en_r4.tsv"):
        for l in open(os.path.join(HERE, f), encoding="utf8"):
            if not l.strip() or l.startswith("#"):
                continue
            s, w, r = l.rstrip("\n").split("\t")
            if s in held:
                continue
            m = re.search(rf"\b{re.escape(w)}\b", s, re.I)
            if m and (w, r) in row_of:
                out.append((s, len(s[:m.start()].encode()), len(s[:m.end()].encode()), row_of[(w, r)]))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("pool"), ap.add_argument("pos"), ap.add_argument("sense")
    ap.add_argument("--out", required=True), ap.add_argument("--data", required=True), ap.add_argument("--dev")
    ap.add_argument("--d", type=int, default=64), ap.add_argument("--hidden", type=int, default=192), ap.add_argument("--buckets", type=int, default=65536)
    ap.add_argument("--steps", type=int, default=30000), ap.add_argument("--batch", type=int, default=256), ap.add_argument("--lr", type=float, default=1e-3)
    ap.add_argument("--per-word", type=int, default=4000), ap.add_argument("--floor", type=float, default=0.2), ap.add_argument("--seed-share", type=float, default=0.1)
    ap.add_argument("--smooth", type=float, default=0.05), ap.add_argument("--threads", type=int, default=4), ap.add_argument("--rng", type=int, default=0)
    ap.add_argument("--cache", help="reuse / write the featurised pool here (npz)")
    ap.add_argument("--held", help="evaluation sentences, one per line: never trained on")
    ap.add_argument("--frames", help="JSONL of homograph_seed_r4.py: more author-written seeds")
    ap.add_argument("--pool-words", action="store_true", help="seeds only for the words of POOL (an add-on network, tools/homograph_addon.py)")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    torch.set_num_threads(a.threads); torch.manual_seed(a.rng)
    rnd = random.Random(a.rng)
    table = T.load_table(os.path.join(ROOT, "data", "en_homograph.tsv")); R = len(table)
    row_of = {(w, r): i for i, (w, r, *_x) in enumerate(table)}
    rows_of = collections.defaultdict(list)
    for i, (w, *_x) in enumerate(table):
        rows_of[w].append(i)
    mask = torch.zeros(R, R, dtype=torch.bool)
    for rs in rows_of.values():
        for r in rs:
            mask[r, rs] = True
    t0 = time.time()

    def feats(items):
        units = T.rust_units([(s, x, y) for s, x, y, _ in items], a.data)
        keep = [i for i, u in enumerate(units) if u is not None]
        x = S.featurize("bag3", a.buckets, [(units[i][1], units[i][0]) for i in keep], procs=a.threads)
        return x, np.array([items[i][3] for i in keep], np.int32), keep

    if a.cache and os.path.exists(a.cache):
        z = np.load(a.cache); X, Y, SX, SY, nb = z["X"], z["Y"], z["SX"], z["SY"], int(z["nb"])
        if nb != a.buckets:  # a smaller table: the hash is taken modulo the bucket count
            assert nb % a.buckets == 0
            X, SX = (np.where(v == nb, a.buckets, v % a.buckets) for v in (X, SX))
    else:
        sense = {}
        for l in open(a.sense):
            i, r, m = l.rstrip("\n").split("\t"); sense[int(i)] = (r, float(m))
        by = collections.defaultdict(list); held = Held(a.held); n_held = 0
        for i, (l, t) in enumerate(zip(open(a.pool, encoding="utf8"), open(a.pos))):
            o = json.loads(l)
            if o["s"] in held:
                n_held += 1
                continue
            r = L.label(o, t.rstrip("\n").split("\t"), sense.get(i))
            if r:
                by[row_of[(o["word"], r)]].append((o["s"], o["a"], o["b"], row_of[(o["word"], r)]))
        items = []
        for r, v in by.items():
            items += rnd.sample(v, a.per_word) if len(v) > a.per_word else v
        few = [f"{table[r][0]}:{table[r][1]}={len(by.get(r, []))}" for r in range(R) if len(by.get(r, [])) < 20]
        print(f"{n_held} dropped as held-out, {sum(map(len, by.values()))} labelled, {len(items)} kept, readings with fewer than 20: {len(few)}\n  {' '.join(few)}", flush=True)
        X, Y, _ = feats(items)
        sd = seeds(row_of, held)
        for l in open(a.frames, encoding="utf8") if a.frames else ():
            o = json.loads(l)
            if o["s"] not in held:
                sd.append((o["s"], o["a"], o["b"], o["row"]))
        if a.pool_words:
            have = {table[r][0] for r in by}; sd = [x for x in sd if table[x[3]][0] in have]
        SX, SY, _ = feats(sd)
        if a.cache:
            np.savez(a.cache, X=X, Y=Y, SX=SX, SY=SY, nb=a.buckets)
    print(f"pool {X.shape} seeds {SX.shape} [{time.time() - t0:.0f}s]", flush=True)
    idx = [np.where(Y == r)[0] for r in range(R)]
    words = [w for w in rows_of if any(len(idx[r]) for r in rows_of[w])]
    q = {}
    for w in words:
        n = np.array([len(idx[r]) for r in rows_of[w]], float); p = n / n.sum()
        p = np.where(n >= 10, np.maximum(p, a.floor), 0 if n.max() >= 10 else p); q[w] = p / p.sum()
    row_p = np.zeros(R)
    for w in words:
        for r, p in zip(rows_of[w], q[w]):
            row_p[r] = p / len(words)
    nrnd = np.random.default_rng(a.rng)
    dev = None
    if a.dev:
        recs = [json.loads(l) for l in open(a.dev, encoding="utf8")]
        recs = [o for o in recs if o.get("gold_rows")]
        dx, _, keep = feats([(o["s"], o["a"], o["b"], rows_of[o["word"]][0]) for o in recs])
        dev = (torch.from_numpy(dx.astype(np.int64)), [recs[i] for i in keep])
    model = S.Bag(R, a.d, a.hidden, a.buckets)
    opt = torch.optim.AdamW(model.parameters(), lr=a.lr, weight_decay=0.01, betas=(0.9, 0.98))

    def evaluate():
        model.eval(); ok = collections.defaultdict(lambda: [0, 0])
        with torch.inference_mode():
            for k in range(0, len(dev[1]), 4096):
                lg = model(dev[0][k:k + 4096])
                for o, z in zip(dev[1][k:k + 4096], lg):
                    rs = rows_of[o["word"]]; p = rs[int(z[rs].argmax())]
                    c = ok[o["set"]]; c[0] += p in o["gold_rows"]; c[1] += 1
        model.train()
        return " ".join(f"{k} {c[0] / c[1]:.4f} (n={c[1]})" for k, c in ok.items())

    t1 = time.time(); ns = int(a.batch * a.seed_share)
    for step in range(a.steps):
        for g in opt.param_groups:
            g["lr"] = a.lr * min(1.0, (step + 1) / 300) * (0.5 * (1 + np.cos(np.pi * step / a.steps)) * 0.99 + 0.01)
        rs = nrnd.choice(R, a.batch - ns, p=row_p)
        pick = np.array([idx[r][nrnd.integers(len(idx[r]))] for r in rs]); sp = nrnd.integers(len(SY), size=ns)
        x = torch.from_numpy(np.concatenate([X[pick], SX[sp]]).astype(np.int64)); y = torch.from_numpy(np.concatenate([Y[pick], SY[sp]]).astype(np.int64))
        mk = mask[y]; lp = model(x).masked_fill(~mk, -1e4).log_softmax(1)
        loss = (-(1 - a.smooth) * lp.gather(1, y[:, None])[:, 0] - a.smooth * (lp * mk).sum(1) / mk.sum(1)).mean()
        opt.zero_grad(); loss.backward(); torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0); opt.step()
        if step == 300 or (step + 1) % 5000 == 0:
            print(f"step {step + 1} loss {loss.item():.3f} [{(time.time() - t1) / 60:.1f} min] {evaluate() if dev else ''}", flush=True)
    torch.save(model.state_dict(), os.path.join(a.out, "bag3.pt"))


if __name__ == "__main__":
    main()
