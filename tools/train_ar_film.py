# /// script
# requires-python = ">=3.10"
# dependencies = ["torch", "numpy"]
# ///
"""Arabic diacritization tagger conditioned on the variety by FiLM (src/ar.rs, src/tagger.rs).

The model is the character encoder of tools/train_ar.py (tools/g2pt_common.py Block, the same G2PT
file) with one change: instead of a tag character in front of the text, the variety enters every
block through feature-wise linear modulation,

    c       = sum of the embeddings of the variety's path in the tree  (DIALECT_TREE below)
    γ, β    = film.{l}(c)                                               (one linear map per block)
    h       = (1 + γ) ⊙ h + β                                            (after block l)

The tree is   msa | colloquial -> region -> sub-dialect   (e.g. colloquial / LEV / ar-lb). A path
is summed, so a sub-dialect is its region plus a residual. The region and sub-dialect embeddings start
at zero, so a node with no rows of its own reads exactly as its parent; during training the
sub-dialect is dropped from the path with probability --drop-leaf and the region with --drop-region,
which teaches each parent to stand for the average of its children. src/ar.rs builds the same path
and skips nodes the file does not know.

Heads per letter: vow (8 mark classes - a i u F K D o), stress (2: shadda) and cons, the reading of the
letters whose sound depends on the word and the variety: ق ج ك ث ذ ظ ض (CONS classes, CONS_LEGAL per letter)
tāʾ marbūṭa (silent, or t in the construct state) and the long-vowel letters و ي (plain, or "m": the mid vowel
ē ō of an old diphthong). A row carries those labels in "c" (one code per
character, CODE below, "." = unknown, out of the loss) and optional weights in "cw" (a digit per character,
weight (digit + 1) / 10). Rows without "c" train the two other heads only; a row with "nov" trains only cons.

A row with "g": 1 is vowelled on the surface (every letter marked, sukun and helping vowels written): the
extra node `gold` joins its path, so the convention of those rows can be asked for at run time.

Rows: jsonl, one sentence per line: "t" the bare text, "v" one mark code per character (- a i u F K D o),
"s" one digit per character (1 = shadda), "d" the variety: a polyg2p code (ar, ar-ps, ar-lb, ...) or the
short tags of tools/train_ar.py (M = ar, P = ar-ps).

usage: uv run tools/train_ar_film.py ROWS.jsonl[@K][,MORE.jsonl[@K]] outdir [--exclude test1.txt,test2.txt]
           [--exclude-n 5] [--mask-unmarked] [--d 256 --layers 6 --ff 768 --cond 32] [--no-film]
  @K         repeat that file's training rows K times.
  --exclude  plain or diacritized text files (one line per item); training rows sharing a run of
             --exclude-n words with any of their lines are dropped (benchmark hygiene). Five words also
             catches set phrases; ten words catches shared passages only.
  --mask-unmarked  leave bare letters of partly vowelled rows out of the loss (see trainable()).
  --no-film  the tag-character model of tools/train_ar.py on the same rows (ablation).
"""
from __future__ import annotations

import argparse
import json
import os
import random
import re
import sys
import time
import unicodedata

import torch
import torch.nn as nn
import torch.nn.functional as F

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from g2pt_common import Block, write_g2pt  # noqa: E402

PAD, UNK = 0, 1
VOW = ["-", "a", "i", "u", "F", "K", "D", "o"]
# cons head: class 0 = the letter's plain reading (tāʾ marbūṭa silent), then the reflexes
CONS = ["-", "q", "ʔ", "g", "k", "dʒ", "ʒ", "j", "tʃ", "ts", "θ", "t", "s", "ð", "d", "z", "ðˤ", "dˤ", "zˤ", "m"]
CODE = {"0": "-", "q": "q", "ʔ": "ʔ", "g": "g", "k": "k", "J": "dʒ", "ʒ": "ʒ", "j": "j", "C": "tʃ", "c": "ts", "θ": "θ", "t": "t", "s": "s",
        "ð": "ð", "d": "d", "z": "z", "Z": "ðˤ", "D": "dˤ", "X": "zˤ", "m": "m"}
CI = {c: i for i, c in enumerate(CONS)}
CONS_LEGAL = {"ق": ["q", "ʔ", "g", "k"], "ج": ["dʒ", "ʒ", "g", "j"], "ك": ["k", "tʃ", "ts"], "ث": ["θ", "t", "s"], "ذ": ["ð", "d", "z"],
              "ظ": ["ðˤ", "dˤ", "zˤ"], "ض": ["dˤ", "ðˤ"], "ة": ["-", "t"], "و": ["-", "m"], "ي": ["-", "m"]}
N_CONS, N_VOW = len(CONS), len(VOW)
VI = {c: i for i, c in enumerate(VOW)}
SHORT = {"M": "ar", "P": "ar-ps", "S": "ar-sy", "L": "ar-lb", "J": "ar-jo", "V": "ar-lev"}

# region of every colloquial code; a code equal to its region's generic code has no node of its own.
# Kept in step with src/ar.rs (Dialect::path).
REGION = {
    "ar-lev": "LEV", "ar-lb": "LEV", "ar-sy": "LEV", "ar-jo": "LEV", "ar-ps": "LEV", "ar-ps-rural": "LEV",
    "ar-eg": "EG", "ar-said": "EG",
    "ar-gulf": "GULF", "ar-najd": "GULF", "ar-hijz": "GULF", "ar-bh": "GULF", "ar-om": "GULF", "ar-bdw": "GULF",
    "ar-iq": "IQ", "ar-ye": "YE", "ar-sd": "SD",
    "ar-ma": "MAG", "ar-dz": "MAG", "ar-tn": "MAG", "ar-ly": "MAG",
}
GENERIC = {"ar-lev", "ar-gulf", "ar-iq", "ar-ye", "ar-sd"}
NODES = ["msa", "colloquial"] + sorted(set(REGION.values())) + sorted(c for c in REGION if c not in GENERIC) + ["gold"]
NI = {n: i for i, n in enumerate(NODES)}
# tag characters of the --no-film ablation (tools/train_ar.py's, extended)
TAGCH = {c: chr(0xE001 + i) for i, c in enumerate(["ar", "ar-ps", "ar-sy", "ar-lb", "ar-jo", "ar-lev", "ar-eg", "ar-said", "ar-gulf", "ar-najd",
                                                   "ar-hijz", "ar-bh", "ar-om", "ar-bdw", "ar-iq", "ar-ye", "ar-sd", "ar-ma", "ar-dz", "ar-tn", "ar-ly"])}
TAGCH["ar-ps-rural"] = TAGCH["ar-ps"]


def path(code: str) -> list[str]:
    if code == "ar":
        return ["msa"]
    p = ["colloquial", REGION[code]]
    if code not in GENERIC:
        p.append(code)
    return p


def is_letter(c: str) -> bool:
    return "ء" <= c <= "ي" or c in "پڤچگ"


class FilmTagger(nn.Module):
    def __init__(self, n_vocab, d=256, heads=4, layers=6, ff=768, max_len=320, drop=0.1, cond=32, film=True):
        super().__init__()
        self.emb = nn.Embedding(n_vocab, d)
        self.pos = nn.Embedding(max_len, d)
        self.enc = nn.ModuleList([Block(d, heads, ff, drop) for _ in range(layers)])
        self.norm = nn.LayerNorm(d)
        self.cons = nn.Linear(d, N_CONS)
        self.vow = nn.Linear(d, N_VOW)
        self.stress = nn.Linear(d, 2)
        self.drop = nn.Dropout(drop)
        self.use_film = film
        self.cons_detach = False
        if film:
            # "emb_dialect": the G2PT writer keeps emb* tensors in f32 (no int8)
            self.emb_dialect = nn.Embedding(len(NODES), cond)
            with torch.no_grad():
                self.emb_dialect.weight.zero_()
                self.emb_dialect.weight[NI["msa"]].normal_(0, 1)
                self.emb_dialect.weight[NI["colloquial"]].normal_(0, 1)
            self.film = nn.ModuleList([nn.Linear(cond, 2 * d) for _ in range(layers)])
            for f in self.film:
                nn.init.normal_(f.weight, std=0.01)
                nn.init.zeros_(f.bias)

    def forward(self, ids, cmask=None):
        """cmask: [B, n_nodes] 0/1 path indicator (FiLM model only)."""
        pos = torch.arange(ids.size(1), device=ids.device)
        x = self.drop(self.emb(ids) + self.pos(pos))
        pad = ids == PAD
        c = cmask @ self.emb_dialect.weight if self.use_film else None
        for li, b in enumerate(self.enc):
            x = b(x, pad)
            if self.use_film:
                g, bt = self.film[li](c).chunk(2, dim=-1)
                x = (1 + g[:, None, :]) * x + bt[:, None, :]
        x = self.norm(x)
        # cons_detach: the cons head reads the encoder without training it
        return self.vow(x), self.stress(x), self.cons(x.detach() if self.cons_detach else x)


def trainable(t: str, v: str, s: str) -> list[bool]:
    """Which letters carry a label the loss may use. Rows can be vowelled only in part: a letter left
    bare there means "not marked", not "no vowel". Training those letters as "-" taught the tagger to
    leave letters bare. A bare letter keeps its "-" label only where full vowelling also writes none:
      - the last letter of a word (pausal rows: the case vowel is removed on purpose);
      - alef, alef maqsura, alef madda, tāʾ marbūṭa, and hamza-under-alef (not always marked);
      - و / ي after damma / kasra (long vowels);
      - the lam of the article before a doubled (sun) letter.
    Every other bare letter, and its shadda label, is left out of the loss."""
    n = len(t)
    out = [True] * n
    for k, c in enumerate(t):
        if not is_letter(c) or v[k] != "-" or s[k] != "0":
            continue
        if k + 1 == n or not is_letter(t[k + 1]) or c in "اىآةإ":
            continue
        if c in "وي" and k > 0 and v[k - 1] == ("u" if c == "و" else "i"):
            continue
        if c == "ل" and k > 0 and t[k - 1] in "ال" and s[k + 1] == "1":
            w0 = k - 1
            while w0 > 0 and is_letter(t[w0 - 1]):
                w0 -= 1
            if k - w0 <= 3:  # ال / وال / بال / لل / ولل
                continue
        out[k] = False
    return out


def shingles(text: str, n: int = 5):
    # marks out, punctuation to spaces: a test line "كتب، ثم" must match a training row "كتب ، ثم" or "كتب ثم"
    w = "".join(" " if unicodedata.category(ch).startswith("P") else ch
                for ch in text if not ("ً" <= ch <= "ْ") and ch != "ٰ").split()
    return {" ".join(w[i:i + n]) for i in range(max(0, len(w) - n + 1))}


def load_rows(paths, exclude, film, limit=None, exclude_n=5):
    """paths: comma-separated jsonl files; "FILE@K" repeats that file's rows K times."""
    bad = set()
    for p in filter(None, (exclude or "").split(",")):
        for line in open(p, encoding="utf-8"):
            bad |= shingles(line, exclude_n)
    rows, dropped = [], 0
    for spec in paths.split(","):
        p, _, rep = spec.partition("@")
        for line in open(p, encoding="utf8"):
            r = json.loads(line)
            if bad and shingles(r["t"], exclude_n) & bad:
                dropped += 1
                continue
            r["k"] = int(rep or 1)
            r["d"] = SHORT.get(r.get("d", "M"), r.get("d", "ar"))
            if not film:
                r["t"] = TAGCH.get(r["d"], TAGCH["ar-lev"] if r["d"] != "ar" else TAGCH["ar"]) + r["t"]
                r["v"] = "-" + r["v"]
                r["s"] = "0" + r["s"]
            rows.append(r)
            if limit and len(rows) >= limit:
                break
    print(f"rows {len(rows)}, dropped for benchmark overlap ({exclude_n}-word runs) {dropped}", flush=True)
    return rows


def crop(r):
    """a copy of the row cut down to one to three neighbouring words: single words and short phrases are what
    a phonemizer is often given, and the rows are whole sentences"""
    spans = [(m.start(), m.end()) for m in re.finditer(r"\S+", r["t"])]
    n = random.choices((1, 2, 3), (0.6, 0.25, 0.15))[0]
    if len(spans) <= n:
        return None
    i = random.randrange(len(spans) - n + 1)
    a, b = spans[i][0], spans[i + n - 1][1]
    out = dict(r)
    for key in ("t", "t0", "v", "s", "c", "cw"):
        if key in r:
            out[key] = r[key][a:b]
    # the construct state needs the next word: a tāʾ marbūṭa that ends the crop is silent
    if "c" in out and out["t"].rstrip("؟!.,،:؛\"»)").endswith("ة"):
        k = out["t"].rindex("ة")
        if out["c"][k] == "t":
            if r.get("g"):
                # surface vowels write the construct form into the word itself (raʔbit, not raʔaba): no such crop
                return None
            out["c"] = out["c"][:k] + "0" + out["c"][k + 1:]
    return out


def bare_hamza(r):
    """a copy of the row as casual writers type it: أ and إ as a bare alif and, in half of the dialect rows, a
    word-final tāʾ marbūṭa as ه (جبنه, حاجه; not in the construct state, where it is a t). The marks stay where
    they were."""
    t = r["t"].replace("أ", "ا").replace("إ", "ا")
    c = r.get("c")
    if path(r["d"])[0] != "msa" and random.random() < 0.5:
        ch = list(t)
        cl = list(c) if c else None
        for k, x in enumerate(ch):
            if x == "ة" and (k + 1 == len(ch) or not is_letter(ch[k + 1])) and not (cl and cl[k] == "t"):
                ch[k] = "ه"
                if cl:
                    cl[k] = "."
        t = "".join(ch)
        c = "".join(cl) if cl else c
    if t == r["t"]:
        return None
    out = dict(r)
    out["t"] = t
    if c:
        out["c"] = c
    out["t0"] = r["t"]  # which letters count as marked is still decided on the text as the source wrote it
    return out


def build_vocab(rows, min_count=3):
    cnt = {}
    for r in rows:
        for ch in r["t"]:
            cnt[ch] = cnt.get(ch, 0) + 1
    return {c: i + 2 for i, c in enumerate(sorted(c for c, n in cnt.items() if n >= min_count))}


def cond_mask(codes, drop_leaf=0.0, drop_region=0.0, gold=None):
    m = torch.zeros(len(codes), len(NODES))
    for j, code in enumerate(codes):
        p = path(code)
        if len(p) == 3 and random.random() < drop_leaf:
            p = p[:2]
        if len(p) >= 2 and random.random() < drop_region:
            p = p[:1]
        for n in p:
            m[j, NI[n]] = 1.0
        if gold and gold[j]:
            m[j, NI["gold"]] = 1.0
    return m


LEGAL = None


def legal_mask(vocab):
    """[n_vocab, N_CONS] additive mask: 0 on the classes a letter may take, -1e4 elsewhere"""
    m = torch.full((len(vocab) + 2, N_CONS), -1e4)
    for ch, cl in CONS_LEGAL.items():
        if ch in vocab:
            for c in cl:
                m[vocab[ch], CI[c]] = 0.0
    return m


def make_batches(rows, vocab, max_len, tokens_per_batch, shuffle=True, mask_unmarked=False):
    idx = list(range(len(rows)))
    if shuffle:
        random.shuffle(idx)
    idx.sort(key=lambda i: len(rows[i]["t"]) + (random.random() * 8 if shuffle else 0))
    chunks, cur, cur_max = [], [], 0
    for i in idx:
        L = min(len(rows[i]["t"]), max_len)
        if cur and max(cur_max, L) * (len(cur) + 1) > tokens_per_batch:
            chunks.append(cur)
            cur, cur_max = [], 0
        cur.append(i)
        cur_max = max(cur_max, L)
    if cur:
        chunks.append(cur)
    if shuffle:
        random.shuffle(chunks)
    for ch in chunks:
        L = min(max(len(rows[i]["t"]) for i in ch), max_len)
        ids = torch.zeros(len(ch), L, dtype=torch.long)
        yv = torch.full((len(ch), L), -100, dtype=torch.long)
        ys = torch.full((len(ch), L), -100, dtype=torch.long)
        yc = torch.full((len(ch), L), -100, dtype=torch.long)
        wc = torch.zeros(len(ch), L)
        for j, i in enumerate(ch):
            r = rows[i]
            t = r["t"][:L]
            ids[j, : len(t)] = torch.tensor([vocab.get(c, UNK) for c in t])
            if not r.get("nov"):
                ok = trainable(r.get("t0") or r["t"], r["v"], r["s"])[:L] if mask_unmarked and not r.get("g") else [True] * len(t)
                for p, c in enumerate(t):
                    if is_letter(c) and ok[p]:
                        yv[j, p] = VI.get(r["v"][p], 0)
                        ys[j, p] = int(r["s"][p])
            cl = r.get("c")
            if cl:
                cw = r.get("cw")
                for p, c in enumerate(t):
                    k = CODE.get(cl[p])
                    if k is not None and k in CONS_LEGAL.get(c, ()):
                        yc[j, p] = CI[k]
                        wc[j, p] = (int(cw[p]) + 1) / 10 if cw else 1.0
        yield ch, ids, yv, ys, yc, wc


@torch.no_grad()
def evaluate(model, rows, vocab, max_len, dev, mask_unmarked=False):
    model.eval()
    by = {}
    cons = [0, 0]
    for ch, ids, yv, ys, yc, wc in make_batches(rows, vocab, max_len, 16000, shuffle=False, mask_unmarked=mask_unmarked):
        cm = cond_mask([rows[i]["d"] for i in ch], gold=[rows[i].get("g") for i in ch]).to(dev)
        ids = ids.to(dev)
        lv, ls, lc = model(ids, cm)
        good = (lv.argmax(-1).cpu() == yv) & (ls.argmax(-1).cpu() == ys)
        m = yv != -100
        pc = (lc + LEGAL.to(dev)[ids]).argmax(-1).cpu()
        mc = yc != -100
        cons[0] += int(((pc == yc) & mc).sum())
        cons[1] += int(mc.sum())
        for j, i in enumerate(ch):
            k = rows[i]["d"] + ("+gold" if rows[i].get("g") else "")
            a = by.setdefault(k, [0, 0])
            a[0] += int((good[j] & m[j]).sum())
            a[1] += int(m[j].sum())
    model.train()
    tot = [sum(v[0] for v in by.values()), sum(v[1] for v in by.values())]
    out = {"letter_acc": tot[0] / max(1, tot[1]), "cons_acc": cons[0] / max(1, cons[1])}
    out.update({f"acc_{k}": v[0] / max(1, v[1]) for k, v in sorted(by.items()) if v[1]})
    return out


def export(model, vocab, path_, cfg, film, int8=False, trained=None):
    header = {"magic": "G2PT", "config": cfg, "vocab": vocab, "cons_vocab": CONS, "vow_vocab": VOW,
              "letter_cons": {ch: [CI[c] for c in cl] for ch, cl in CONS_LEGAL.items()}, "tensors": []}
    if film:
        header["dialect_nodes"] = NODES
        if trained:
            # nodes that read through their own path; src/ar.rs conditions a variety on its region only if it is listed
            header["trained_nodes"] = trained
    return write_g2pt(model.state_dict(), header, path_, int8=int8)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("data")
    ap.add_argument("outdir")
    ap.add_argument("--exclude", default="")
    ap.add_argument("--exclude-n", type=int, default=5)
    ap.add_argument("--mask-unmarked", action="store_true")
    ap.add_argument("--no-film", action="store_true")
    ap.add_argument("--epochs", type=int, default=3)
    ap.add_argument("--d", type=int, default=256)
    ap.add_argument("--heads", type=int, default=4)
    ap.add_argument("--layers", type=int, default=6)
    ap.add_argument("--ff", type=int, default=768)
    ap.add_argument("--cond", type=int, default=32)
    ap.add_argument("--max-len", type=int, default=320)
    ap.add_argument("--tokens", type=int, default=16384)
    ap.add_argument("--lr", type=float, default=1e-3)
    ap.add_argument("--heldout", type=int, default=3000)
    ap.add_argument("--drop-leaf", type=float, default=0.25)
    ap.add_argument("--drop-region", type=float, default=0.1)
    ap.add_argument("--limit", type=int, default=None)
    ap.add_argument("--hours", type=float, default=99)
    ap.add_argument("--eval-every", type=int, default=2000)
    ap.add_argument("--int8", action="store_true")
    ap.add_argument("--seed", type=int, default=0)
    ap.add_argument("--cons-weight", type=float, default=1.0, help="weight of the cons head loss")
    ap.add_argument("--crop", type=float, default=0.0, help="add a 1-3 word crop of this share of the training rows")
    ap.add_argument("--bare-hamza", type=float, default=0.0, help="add a copy of this share of the training rows in casual spelling (bare_hamza())")
    ap.add_argument("--cons-detach", action="store_true", help="no gradient from the cons head into the encoder")
    ap.add_argument("--stop-step", type=int, default=0, help="stop after this many steps (probes)")
    ap.add_argument("--gpu-mib", type=int, default=0, help="never allocate more GPU memory than this (the run fails instead)")
    ap.add_argument("--resume-step", type=int, default=0,
                    help="with --init and the arguments of the stopped run: the step its checkpoint was saved at; the "
                         "learning-rate schedule goes on from there and the run ends at the planned step")
    ap.add_argument("--init", default="", help="start from this ar-diac.pt (same sizes and vocabulary rows): fine-tuning")
    a = ap.parse_args()
    random.seed(a.seed)
    torch.manual_seed(a.seed)
    film = not a.no_film
    os.makedirs(a.outdir, exist_ok=True)
    dev = "cuda" if torch.cuda.is_available() else "cpu"
    if a.gpu_mib and dev == "cuda":
        torch.cuda.set_per_process_memory_fraction(a.gpu_mib * 2**20 / torch.cuda.get_device_properties(0).total_memory)
    rows = load_rows(a.data, a.exclude, film, a.limit, a.exclude_n)
    random.shuffle(rows)
    test, train = rows[: a.heldout], rows[a.heldout:]
    train = [r for r in train for _ in range(r.get("k", 1))]
    if a.bare_hamza > 0:
        bare = [b for b in (bare_hamza(r) for r in train if random.random() < a.bare_hamza) if b]
        print(f"bare hamza: {len(bare)} rows added", flush=True)
        train += bare
    if a.crop > 0:
        cut = [c for c in (crop(r) for r in train if not r.get("nov") and random.random() < a.crop) if c]
        print(f"crop: {len(cut)} rows of one to three words added", flush=True)
        train += cut
    vocab = build_vocab(train)
    if a.init and os.path.exists(os.path.splitext(a.init)[0] + ".g2p"):
        # fine-tuning keeps the checkpoint's character table (new rows may bring characters it never had: UNK)
        with open(os.path.splitext(a.init)[0] + ".g2p", "rb") as f:
            f.read(4)
            vocab = json.loads(f.read(int.from_bytes(f.read(4), "little")).decode("utf8"))["vocab"]
    cfg = dict(d=a.d, heads=a.heads, layers=a.layers, ff=a.ff, max_len=a.max_len, n_vocab=len(vocab) + 2,
               n_cons=N_CONS, n_vow=N_VOW)
    if film:
        cfg["cond"] = a.cond
    model = FilmTagger(cfg["n_vocab"], a.d, a.heads, a.layers, a.ff, a.max_len, cond=a.cond, film=film).to(dev)
    global LEGAL
    LEGAL = legal_mask(vocab)
    model.cons_detach = a.cons_detach
    if a.init:
        model.load_state_dict(torch.load(a.init, map_location=dev))
    trained = sorted({n for r in train for n in path(r["d"])} | ({"gold"} if any(r.get("g") for r in train) else set()), key=NI.get) if film else None
    if film:
        # nodes without rows stay exactly zero (read as their parent): no gradient, no weight decay drift
        keep = torch.zeros(len(NODES), 1, device=dev)
        keep[[NI[n] for n in trained]] = 1.0
        model.emb_dialect.weight.register_hook(lambda g: g * keep)
        print("trained nodes", trained, flush=True)
    nparam = sum(p.numel() for p in model.parameters())
    print(f"train {len(train)} test {len(test)} vocab {len(vocab)} params {nparam/1e6:.2f}M dev {dev} film {film}", flush=True)
    opt = torch.optim.AdamW(model.parameters(), lr=a.lr, weight_decay=0.01, betas=(0.9, 0.98))
    if a.mask_unmarked:
        kept = sum(sum(trainable(r["t"], r["v"], r["s"])[p] for p, c in enumerate(r["t"]) if is_letter(c)) for r in train[:20000])
        allc = sum(1 for r in train[:20000] for c in r["t"] if is_letter(c))
        print(f"mask_unmarked: {100 * (1 - kept / max(1, allc)):.2f}% of letters out of the loss (first 20k rows)", flush=True)
    total = sum(1 for _ in make_batches(train, vocab, a.max_len, a.tokens, shuffle=False)) * a.epochs
    sched = torch.optim.lr_scheduler.OneCycleLR(opt, max_lr=a.lr, total_steps=total + 10, pct_start=0.05,
                                                anneal_strategy="cos", div_factor=20, final_div_factor=100)
    t0, best, step = time.time(), -1.0, 0
    if a.resume_step:
        for _ in range(a.resume_step):
            opt.step()
            sched.step()
        opt.zero_grad()
        step, a.stop_step = a.resume_step, a.stop_step or total
        print(f"resumed at step {step} of {total}, lr {sched.get_last_lr()[0]:.2e}", flush=True)
    log = open(os.path.join(a.outdir, "train.log"), "a")

    def do_eval(tag):
        nonlocal best
        res = evaluate(model, test, vocab, a.max_len, dev, a.mask_unmarked)
        msg = f"{tag} step {step} " + " ".join(f"{k} {v:.4f}" for k, v in res.items()) + f" {(time.time()-t0)/60:.1f}min"
        print(msg, flush=True)
        log.write(msg + "\n")
        log.flush()
        if res["letter_acc"] > best:
            best = res["letter_acc"]
            torch.save(model.state_dict(), os.path.join(a.outdir, "ar-diac.pt"))
            size = export(model, vocab, os.path.join(a.outdir, "ar-diac.g2p"), cfg, film, trained=trained)
            if a.int8:
                export(model, vocab, os.path.join(a.outdir, "ar-diac-int8.g2p"), cfg, film, int8=True, trained=trained)
            print(f"  saved ar-diac.g2p ({size/1e6:.1f} MB)", flush=True)

    for ep in range(a.epochs):
        tot, n = 0.0, 0
        for ch, ids, yv, ys, yc, wc in make_batches(train, vocab, a.max_len, a.tokens, mask_unmarked=a.mask_unmarked):
            cm = cond_mask([train[i]["d"] for i in ch], a.drop_leaf, a.drop_region, gold=[train[i].get("g") for i in ch]).to(dev)
            ids, yv, ys, yc, wc = ids.to(dev), yv.to(dev), ys.to(dev), yc.to(dev), wc.to(dev)
            lv, ls, lc = model(ids, cm)
            loss = lv.sum() * 0.0
            if (yv != -100).any():
                loss = F.cross_entropy(lv.reshape(-1, N_VOW), yv.reshape(-1), ignore_index=-100, label_smoothing=0.05) \
                    + F.cross_entropy(ls.reshape(-1, 2), ys.reshape(-1), ignore_index=-100, label_smoothing=0.05)
            if (yc != -100).any():
                # softmax over the classes the letter may take; each label carries its weight
                lcm = (lc + LEGAL.to(dev)[ids]).reshape(-1, N_CONS)
                ce = F.cross_entropy(lcm, yc.reshape(-1), ignore_index=-100, reduction="none")
                loss = loss + a.cons_weight * (ce * wc.reshape(-1)).sum() / wc.sum().clamp(min=1.0)
            opt.zero_grad(set_to_none=True)
            loss.backward()
            nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            opt.step()
            if step < total:
                sched.step()
            step += 1
            tot += loss.item()
            n += 1
            if step % 500 == 0:
                print(f"ep {ep+1} step {step}/{total} loss {tot/n:.4f} {step/(time.time()-t0):.1f} step/s", flush=True)
            if step % a.eval_every == 0:
                do_eval(f"ep {ep+1}")
            if (time.time() - t0) / 3600 > a.hours or a.stop_step and step >= a.stop_step:
                break
        do_eval(f"END ep {ep+1} loss {tot/max(n,1):.4f}")
        if (time.time() - t0) / 3600 > a.hours or a.stop_step and step >= a.stop_step:
            break
    if torch.cuda.is_available():
        print(f"peak_mib {torch.cuda.max_memory_allocated() / 2**20:.0f}", flush=True)
    print("best", best)


if __name__ == "__main__":
    main()
