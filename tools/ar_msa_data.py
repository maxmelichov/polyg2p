# /// script
# requires-python = ">=3.10"
# dependencies = ["torch", "numpy"]
# ///
"""Training rows for the MSA diacritizer of the wheel (tools/train_ar_msa.py).

Every input may be redistributed in an Apache-2.0 package (NOTICE):

  raw text   UN records (UN Parallel Corpus), Global Voices (CC BY 3.0), Tatoeba (CC BY 2.0), Common Voice sentences (CC0),
             MASSIVE ar-SA (CC BY 4.0). No Wikipedia, no Tashkeela.
  teacher    CATT encoder-only weights (Apache-2.0, github.com/abjadai/catt); the inference code below is our own
  lexicon    Arabic lexemes of Wikidata (CC0): lemmas and inflected forms with their vowels
  vowelled   the Van Dyck Bible (public domain, eBible.org arb-vd) and the ClArTTS train transcripts (CC BY 4.0)

Steps:
  raw    clean, cut and deduplicate the sentences; drop every sentence that shares five words in a row with an evaluation text
  label  the teacher's marks for each sentence, moved to the nearest vocalisation Wikidata lists for the word when the
         teacher finds that one nearly as likely (2.5 nats), with the final vowels a semi-pausal reading says: those of
         perfect verbs, particles and pronouns stay, case and mood vowels go
  extra  the vowelled texts in the same convention, and single words: lemmas in the citation form, corpus words, inflected forms

usage: uv run tools/ar_msa_data.py raw|label|extra DIR
  DIR holds gv.ar.gz, tatoeba.bz2, cv.txt, massive_ar.jsonl, unpc.sample.gz, vd/*.usfm, clartts.jsonl, ar_lexemes.jsonl
  (id, category, lemmas, [forms, features, ipa]), catt.pt, exclude/*.txt (the evaluation texts); the rows are written there.
"""

from __future__ import annotations

import bz2
import collections
import glob
import gzip
import json
import math
import os
import pickle
import random
import re
import sys
import time
import unicodedata

import torch
import torch.nn.functional as F

# ---- teacher
BW = {
    "'": "ء",
    "|": "آ",
    ">": "أ",
    "&": "ؤ",
    "<": "إ",
    "}": "ئ",
    "A": "ا",
    "b": "ب",
    "p": "ة",
    "t": "ت",
    "v": "ث",
    "j": "ج",
    "H": "ح",
    "x": "خ",
    "d": "د",
    "*": "ذ",
    "r": "ر",
    "z": "ز",
    "s": "س",
    "$": "ش",
    "S": "ص",
    "D": "ض",
    "T": "ط",
    "Z": "ظ",
    "E": "ع",
    "g": "غ",
    "f": "ف",
    "q": "ق",
    "k": "ك",
    "l": "ل",
    "m": "م",
    "n": "ن",
    "h": "ه",
    "w": "و",
    "Y": "ى",
    "y": "ي",
    " ": " ",
}
LET = [
    " ",
    "$",
    "&",
    "'",
    "*",
    "<",
    ">",
    "A",
    "D",
    "E",
    "H",
    "S",
    "T",
    "Y",
    "Z",
    "b",
    "d",
    "f",
    "g",
    "h",
    "j",
    "k",
    "l",
    "m",
    "n",
    "p",
    "q",
    "r",
    "s",
    "t",
    "v",
    "w",
    "x",
    "y",
    "z",
    "|",
    "}",
]
ID = {BW[c]: i + 3 for i, c in enumerate(LET)}  # 0 pad 1 bos 2 eos
TAGS = [
    "<PAD>",
    "<BOS>",
    "<EOS>",
    "<NT>",
    "<SD>",
    "<SDD>",
    "<SF>",
    "<SFF>",
    "<SK>",
    "<SKK>",
    "F",
    "K",
    "N",
    "a",
    "i",
    "o",
    "u",
    "~",
]
# (vow class of tools/train_ar.py, shadda) of every tag
VOW = ["-", "a", "i", "u", "F", "K", "D", "o"]
T2 = {
    "<NT>": ("-", 0),
    "<SD>": ("u", 1),
    "<SDD>": ("D", 1),
    "<SF>": ("a", 1),
    "<SFF>": ("F", 1),
    "<SK>": ("i", 1),
    "<SKK>": ("K", 1),
    "F": ("F", 0),
    "K": ("K", 0),
    "N": ("D", 0),
    "a": ("a", 0),
    "i": ("i", 0),
    "o": ("o", 0),
    "u": ("u", 0),
    "~": ("-", 1),
    "<PAD>": ("-", 0),
    "<BOS>": ("-", 0),
    "<EOS>": ("-", 0),
}


class Catt:
    def __init__(self, path, dev="mps", half=True):
        sd = torch.load(path, map_location="cpu", weights_only=True)
        sd = sd.get("state_dict", sd)
        self.sd = {re.sub(r"^transformer\.", "", k): v for k, v in sd.items()}
        self.dt = torch.float16 if half and dev == "mps" else torch.float32
        self.dev = dev
        self.sd = {k: v.to(dev, self.dt) for k, v in self.sd.items() if v.is_floating_point()}
        self.n_layers = 1 + max(int(m.group(1)) for k in self.sd if (m := re.match(r"encoder\.layers\.(\d+)\.", k)))
        d = self.d = self.sd["encoder.emb.tok_emb.weight"].shape[1]
        pos = torch.arange(1024).float()[:, None]
        i2 = torch.arange(0, d, 2).float()
        pe = torch.zeros(1024, d)
        pe[:, 0::2] = torch.sin(pos / 10000 ** (i2 / d))
        pe[:, 1::2] = torch.cos(pos / 10000 ** (i2 / d))
        self.pe = pe.to(dev, self.dt)
        self.h = 16
        # tag -> (vow, shadda) marginals
        M = torch.zeros(len(TAGS), 8)
        S = torch.zeros(len(TAGS))
        for j, t in enumerate(TAGS):
            v, s = T2[t]
            M[j, VOW.index(v)] = 1
            S[j] = s
        self.M, self.S = M.to(dev), S.to(dev)

    def ln(self, x, p):
        x = x.float()
        x = (x - x.mean(-1, keepdim=True)) / torch.sqrt(x.var(-1, unbiased=False, keepdim=True) + 1e-12)
        return (self.sd[p + "gamma"].float() * x + self.sd[p + "beta"].float()).to(self.dt)

    @torch.no_grad()
    def logits(self, ids):
        s = self.sd
        B, L = ids.shape
        x = s["encoder.emb.tok_emb.weight"][ids] + self.pe[:L]
        mask = (ids != 0)[:, None, None, :].expand(B, 1, L, L)
        for l in range(self.n_layers):
            p = f"encoder.layers.{l}."
            q, k, v = (
                F.linear(x, s[p + f"attention.w_{c}.weight"]).view(B, L, self.h, -1).transpose(1, 2) for c in "qkv"
            )
            a = F.scaled_dot_product_attention(q, k, v, attn_mask=mask).transpose(1, 2).reshape(B, L, -1)
            x = self.ln(x + F.linear(a, s[p + "attention.w_concat.weight"]), p + "norm1.")
            f = F.linear(
                F.relu(F.linear(x, s[p + "ffn.linear1.weight"], s[p + "ffn.linear1.bias"])),
                s[p + "ffn.linear2.weight"],
                s[p + "ffn.linear2.bias"],
            )
            x = self.ln(x + f, p + "norm2.")
        return F.linear(x, s["decoder.weight"], s["decoder.bias"])

    def label(self, texts):
        """texts: strings of Arabic letters and single spaces. Returns per text (vow probs Lx8, shadda prob L) on cpu."""
        L = max(map(len, texts))
        ids = torch.zeros(len(texts), L, dtype=torch.long)
        for j, t in enumerate(texts):
            ids[j, : len(t)] = torch.tensor([ID[c] for c in t])  # no BOS / EOS, as the reference inference
        lg = self.logits(ids.to(self.dev)).float()
        lg[..., :3] = -1e4
        p = lg.softmax(-1)
        return (p @ self.M).cpu(), (p @ self.S).cpu()


# ---- lexicon
MK = {"َ": "a", "ِ": "i", "ُ": "u", "ً": "F", "ٍ": "K", "ٌ": "D", "ْ": "o"}
VI = {c: i for i, c in enumerate(VOW)}
SUN = set("تثدذرزسشصضطظلن")


def parse(w):
    """vowelled word -> (letters, [vow], [shadda])"""
    L, v, s = [], [], []
    for c in w:
        if c in MK:
            if v and v[-1] == "-":
                v[-1] = MK[c]
        elif c == "ّ":
            if s:
                s[-1] = 1
        elif c in "ٰـ":
            continue
        else:
            L.append("ا" if c == "ٱ" else c)
            v.append("-")
            s.append(0)
    return "".join(L), v, s


def equiv(L, v, s):
    """per letter the set of marks that read the same as the given one"""
    n = len(L)
    E = []
    for i in range(n):
        x = v[i]
        nx = L[i + 1] if i + 1 < n else ""
        bare = nx and (v[i + 1] in "-F" and nx in "اى" or v[i + 1] in "-o" and not s[i + 1] and nx in "وي")
        if bare and (nx in "اى" and x in "a-o" or nx == "ي" and x in "i-" or nx == "و" and x in "u-"):
            E.append("a-o" if nx in "اى" else ("i-" if nx == "ي" else "u-"))
        elif L[i] == "ا" and x in "-o":
            E.append("-o" + ("ai" if i == 0 else ""))
        elif L[i] == "إ" and x in "-i":
            E.append("-i")
        elif L[i] == "أ" and x == "-":
            E.append("-ao")
        elif x in "-o":
            E.append("-o")
        else:
            E.append(x)
    return E


class Lex:
    def __init__(self, path):
        D = collections.defaultdict(set)
        self.F = {}
        for line in open(path):
            _, _, lemmas, forms, _ = json.loads(line)
            for w in lemmas + [w for reps, _, _ in forms for w in reps]:
                if " " not in w and any(c in MK for c in w):
                    D[parse(w)[0]].add(w)
        for k, ws in D.items():
            c = {}
            for w in ws:
                L, v, s = parse(w)
                if len(L) != len(k):
                    continue
                if sum(x == "-" for x in v[:-1]) - sum(ch in "اويىةآ" for ch in L) > max(1, len(L) // 3):
                    continue  # a half-vowelled entry
                E = equiv(L, v, s)
                c[(tuple(E), tuple(s))] = 1
            if c:
                self.F[k] = list(c)
        self.cache = {}

    PRE = {
        "": [""],
        "و": ["a"],
        "ف": ["a"],
        "ب": ["i"],
        "ل": ["i", "a"],
        "ك": ["a"],
        "س": ["a"],
        "وب": ["ai"],
        "ول": ["ai", "aa"],
        "وس": ["aa"],
        "وك": ["aa"],
        "فب": ["ai"],
        "فل": ["ai", "aa"],
        "فس": ["aa"],
    }

    def article(self, rest, pre):
        """ال + word: marks of the lam and of the first letter"""
        for E, s in self.F.get(rest, ()):
            s = list(s)
            if rest[0] in SUN:
                s[0] = 1
            yield E, s

    def cands(self, w):
        if w in self.cache:
            return self.cache[w]
        out = []
        for E, s in self.F.get(w, ()):
            out.append((list(E), list(s)))
        for p, vs in self.PRE.items():
            if not w.startswith(p) or len(w) - len(p) < 2:
                continue
            r = w[len(p) :]
            for v in vs:
                P = list(v)
                if p and len(r) > 1:
                    for E, s in self.F.get(r, ()):
                        # a proclitic l- b- before a word in ال is written لل / بال
                        if p.endswith("ل") and r.startswith("ال"):
                            continue
                        E = list(E)
                        if r[0] == "ا":
                            E[0] = "-oai"
                        out.append((P + E, [0] * len(p) + list(s)))
                if r.startswith("ال") and len(r) > 3 and not p.endswith(("ل", "س")):
                    if r not in self.F or p:
                        for E, s in self.article(r[2:], p):
                            out.append((P + ["-oa", "-o"] + list(E), [0] * (len(p) + 2) + s))
                if p.endswith("ل") and r.startswith("ل") and len(r) > 2:
                    for E, s in self.article(r[1:], p):
                        out.append((P + ["-o"] + list(E), [0] * (len(p) + 1) + s))
        # pronoun suffixes on a noun or verb form: the stem's own final vowel stays, tāʾ marbūṭa becomes ت
        for suf, marks, sh in (
            ("ها", ["a-o", "-o"], [0, 0]),
            ("هم", ["ui", "-oui"], [0, 0]),
            ("هما", ["ui", "a-o", "-o"], [0, 0, 0]),
            ("نا", ["a-o", "-o"], [0, 0]),
            ("ه", ["ui-"], [0]),
            ("ك", ["ai-"], [0]),
            ("كم", ["u", "-ou"], [0, 0]),
            ("هن", ["ui", "a"], [0, 1]),
        ):
            if not w.endswith(suf) or len(w) - len(suf) < 2:
                continue
            st = w[: len(w) - len(suf)]
            for p, vs in self.PRE.items():
                if not st.startswith(p) or len(st) - len(p) < 2:
                    continue
                r = st[len(p) :]
                for v in vs:
                    for q in (r, r[:-1] + "ة") if r.endswith("ت") else (r,):
                        for E, s in self.F.get(q, ()):
                            if E[-1] in ("F", "K", "D"):
                                continue
                            E = list(E)
                            if E[-1] == "-o" and q.endswith("ة"):
                                E[-1] = "aiu"
                            out.append((list(v) + E + marks, [0] * len(p) + list(s) + sh))
        out = [(e, s) for e, s in out if len(e) == len(w)][:400]
        self.cache[w] = out if len(self.cache) < 600000 else out
        return out

    def pick(self, w, V, S, margin):
        """V: rows of 8 probabilities, S: shadda probabilities of the word's letters. Returns (vow list, shadda list, state)."""
        n = len(w)
        best = [max(range(8), key=V[i].__getitem__) for i in range(n)]
        bs = [S[i] > 0.5 for i in range(n)]
        v0, s0 = [VOW[b] for b in best], [int(x) for x in bs]
        C = self.cands(w)
        if not C:
            return v0, s0, "oov"
        eps = 1e-4

        def lp(E, s):
            t = 0.0
            for i in range(n):
                t += math.log(sum(V[i][VI[c]] for c in E[i]) + eps) + math.log((S[i] if s[i] else 1 - S[i]) + eps)
            return t

        own = lp(equiv(w, v0, s0), s0)
        top = max(C, key=lambda c: lp(*c))
        sc = lp(*top)
        if sc < own - margin:
            return v0, s0, "far"
        E, s = top
        v = [v0[i] if v0[i] in E[i] else E[i][0] for i in range(n)]
        return v, list(s), "same" if v == v0 and list(s) == s0 else "changed"


# ---- final vowels
PAST = {"Q1994301", "Q124351233"}
# particles, pronouns and adverbs whose final vowel is part of the word
KEEP = set(
    """أن إن لأن كأن لكن ثم كيف أين حيث منذ نحن سوف ليس أنت أنتن هو هي هناك هنالك ذلك تلك أولئك هؤلاء الآن مع بعد قبل بين عند تحت فوق خلال حول دون نحو ضد لعل ليت رب حين أمام وراء خلف وسط
بأن فإن وإن وأن ولأن وكأن ولكن فكيف وكيف وأين وحيث بحيث وسوف وليس فليس أليس ونحن وأنت وهو وهي فهو فهي وهناك هاهنا كذلك وكذلك لذلك ولذلك بذلك وبذلك وذلك وتلك لتلك بتلك فذلك فهناك ومع وبعد وقبل وبين وعند وعندئذ وخلال وحول وضد وثمة ثمة آنذاك حينئذ عندئذ يومئذ بعدئذ وقتئذ إذن إن فإن ممن عن من ومن وعن بمن لمن فمن فيمن إما أما أي بلى نعم كلا إياك لو أو هل قد وقد فقد لقد بل ولم فلم لم بم مم عم إلام علام ها لن ولن فلن كي لكي كما""".split()
)


def key(L, v, s):
    E = equiv(L, v, s)
    E[-1] = v[-1]
    return (L, tuple(E), tuple(s))


class Ends:
    def __init__(self, path):
        V, N, self.defective = set(), {}, set()
        for l in open(path):
            i, c, lem, F, _ = json.loads(l)
            items = [(r, g) for r, g, p in F] + ([(lem, ["Q1994301"])] if c == "Q24905" else [])
            for r, g in items:
                for w in r:
                    if " " in w:
                        continue
                    L, v, s = parse(w)
                    if len(L) < 2:
                        continue
                    if c == "Q24905" and PAST & set(g):
                        if v[-1] in "aiu" and L[-1] not in "اىوية":
                            V.add(key(L, v, s))
                    elif c != "Q24905":
                        if v[-1] == "a" and L[-1] != "ة":
                            N[key(L, v, s)] = N.get(key(L, v, s), 0) + 1
                        if v[-1] == "K" and "Q131105" in g:
                            self.defective.add(key(L, v, s))
        self.V, self.N = V, N

    def fix(self, w, v, s):
        """marks of one word as the semi-pausal reading has them"""
        n = len(w)
        x = v[-1]
        if x in "-oF" or n < 2 and w not in ("و", "ف", "ب", "ل", "ك", "س"):
            return v
        if n == 1 or w in KEEP:
            return v
        if x in "aiu":
            for p in ("", "و", "ف", "ل"):
                k = len(p)
                if w.startswith(p) and n - k >= 2:
                    q = key(w[k:], v[k:], s[k:])
                    if q in self.V and not (x == "a" and q in self.N):
                        return v
                    if q in self.V and w[k:] in AMBIG_VERB:
                        return v
        if x == "K":
            for k in (0, 1):
                if n - k > 2 and (k == 0 or w[0] in "وفبلك") and key(w[k:], v[k:], s[k:]) in self.defective:
                    return v
        return v[:-1] + ["-"]


# perfect verbs that are also accusative nouns by their letters, and are verbs in most running text
AMBIG_VERB = set(
    "أصبح صار مات زار ذهب هرب مر ظن طلب أحب شك سد مد رد صد أحدث أصلح ذكر سلم لاذ غزل سأل نفل جاد شاق حث مس سل لف حرم قر عم خص أضحك شب خاف قام عاد سلب نقل ترك قطر حكم أهدأ ألزم جلب صعق سبق عاث".split()
)


# ---- raw text
MARKS = re.compile("[ً-ْٰـ​-‏‪-‮⁦-⁩﻿؜ۖ-ۭ]")
WORD = re.compile("[ء-ي]+")


def clean(s):
    s = unicodedata.normalize("NFKC", s)
    s = MARKS.sub("", s).replace("ٱ", "ا").replace("ی", "ي").replace("ک", "ك")
    return re.sub(r"\s+", " ", s).strip()


def words(s):
    return WORD.findall(MARKS.sub("", unicodedata.normalize("NFKC", s)).replace("ٱ", "ا"))


def grams(s, n=5):
    w = words(s)
    return {" ".join(w[i : i + n]) for i in range(len(w) - n + 1)}


def ok(s):
    a = sum("ء" <= c <= "ي" for c in s)
    o = sum(c.isalpha() for c in s) - a
    return (
        a >= 8 and o <= 2 and a / len(s) > 0.62 and len(s) <= 260 and not re.search(r"(.)\1\1\1", s) and "http" not in s
    )


def cut(s, lim=230):
    for part in re.split(r"(?<=[.!?؟؛:])\s+", s):
        part = part.strip()
        while len(part) > lim:
            c = max(part.rfind("،", 60, lim) + 1, 0) or part.rfind(" ", 0, lim)
            if c <= 0:
                break
            yield part[:c].strip()
            part = part[c:].strip()
        if part:
            yield part


def step_raw(d):
    bad = set()
    for f in glob.glob(d + "exclude/*.txt"):
        for l in open(f):
            bad |= grams(l)
    random.seed(0)
    SRC = {
        "gv": lambda: (l for l in gzip.open(d + "gv.ar.gz", "rt")),
        "cv": lambda: open(d + "cv.txt"),
        "tato": lambda: (l.split("\t")[2] for l in bz2.open(d + "tatoeba.bz2", "rt")),
        "massive": lambda: (json.loads(l)["utt"] for l in open(d + "massive_ar.jsonl")),
        "un": lambda: gzip.open(d + "unpc.sample.gz", "rt"),
    }
    seen, out, st = set(), collections.defaultdict(list), collections.Counter()
    for k, f in SRC.items():
        for raw in f():
            for s in cut(clean(raw)):
                st[k, "in"] += 1
                if not ok(s):
                    st[k, "form"] += 1
                    continue
                key = " ".join(words(s))
                if key in seen:
                    st[k, "dup"] += 1
                    continue
                seen.add(key)
                if grams(s) & bad:
                    st[k, "eval"] += 1
                    continue
                out[k].append(s)
    print(st, {k: len(v) for k, v in out.items()})
    # UN text is large and repetitive: keep the sentences that add rare words (greedy, one pass)
    cnt = collections.Counter(w for k in out if k != "un" for s in out[k] for w in set(words(s)))
    U = out["un"]
    random.shuffle(U)
    keep = []
    target = int(260000)
    for s in U:
        w = set(words(s))
        score = sum(cnt[x] < 12 for x in w)
        if score >= 2 or random.random() < 0.06:
            keep.append(s)
            cnt.update(w)
        if len(keep) >= target:
            break
    out["un"] = keep
    with open(d + "raw.jsonl", "w") as f:
        for k, v in out.items():
            for s in v:
                f.write(json.dumps({"d": k, "t": s}, ensure_ascii=False) + "\n")
    print({k: (len(v), sum(map(len, v))) for k, v in out.items()}, "types", len(cnt))


# ---- labels
def step_label(d):
    OUTF = d + "sent.jsonl"
    R = [json.loads(l) for l in open(d + "raw.jsonl")]
    print(len(R), "rows", flush=True)
    X = Lex(d + "ar_lexemes.jsonl")
    E = Ends(d + "ar_lexemes.jsonl")
    m = Catt(d + "catt.pt")
    print("loaded", flush=True)
    W = [[(x.start(), x.end()) for x in re.finditer("[ء-ي]+", r["t"])] for r in R]
    order = sorted((i for i in range(len(R)) if W[i]), key=lambda i: sum(e - a + 1 for a, e in W[i]))
    st = collections.Counter()
    vocc = collections.Counter()
    t0 = time.time()
    dig = lambda p: str(max(0, min(9, round((p - 0.5) * 18.4))))
    with open(OUTF + ".tmp", "w") as f:
        k = 0
        while k < len(order):
            L = sum(e - a + 1 for a, e in W[order[min(k + 127, len(order) - 1)]])
            bt = order[k : k + max(8, min(256, 24000 // (L + 1)))]
            k += len(bt)
            V, S = m.label([" ".join(R[i]["t"][a:e] for a, e in W[i]) for i in bt])
            V, S = V.numpy(), S.numpy()
            for j, i in enumerate(bt):
                t = R[i]["t"]
                n = len(t)
                v, s, w2, pc, qc = ["-"] * n, ["0"] * n, ["-"] * n, ["9"] * n, ["9"] * n
                p = 0
                for a, e in W[i]:
                    w = t[a:e]
                    Vw, Sw = V[j, p : p + e - a].tolist(), S[j, p : p + e - a].tolist()
                    p += e - a + 1
                    vv, ss, state = X.pick(w, Vw, Sw, 2.5)
                    st[state] += 1
                    end = E.fix(w, vv, ss)
                    if w in ("من", "عن", "ومن", "وعن") and vv[-2] == ("i" if w[-2] == "م" else "a"):
                        # before the article: mina l-, 3ani l-; else min, 3an
                        art = t[e : e + 3] == " ال"
                        end = vv[:-1] + [("a" if w[-2] == "م" else "i") if art else "o"]
                    for q in range(e - a):
                        row = Vw[q]
                        own = max(range(8), key=row.__getitem__)
                        last = q == e - a - 1
                        v[a + q], s[a + q] = end[q], str(int(ss[q]))
                        if VOW[own] == vv[q] and not last:
                            sec = max((x for x in range(8) if x != own), key=row.__getitem__)
                            w2[a + q] = VOW[sec]
                            pc[a + q] = dig(row[own])
                        if int(Sw[q] > 0.5) == ss[q]:
                            qc[a + q] = dig(max(Sw[q], 1 - Sw[q]))
                    vocc[(w, "".join(end), "".join(map(str, map(int, ss))))] += 1
                f.write(
                    json.dumps(
                        {
                            "t": t,
                            "v": "".join(v),
                            "s": "".join(s),
                            "w": "".join(w2),
                            "p": "".join(pc),
                            "q": "".join(qc),
                            "d": "M",
                            "src": R[i]["d"],
                        },
                        ensure_ascii=False,
                    )
                    + "\n"
                )
            if (k // 200) % 40 == 0:
                print(k, len(order), f"{k / (time.time() - t0):.0f} sent/s", dict(st), flush=True)
    os.rename(OUTF + ".tmp", OUTF)
    pickle.dump(vocc, open(OUTF + ".words.pkl", "wb"))
    print("done", dict(st), round(time.time() - t0), "s", flush=True)


# ---- vowelled texts and single words
def step_extra(d):
    random.seed(0)
    E = Ends(d + "ar_lexemes.jsonl")
    T = pickle.load(open(d + "sent.jsonl.words.pkl", "rb"))  # (word, marks, shadda) -> count
    dom = {}
    for (w, v, s), c in T.items():
        if c > dom.get(w, (0,))[0]:
            dom[w] = (c, v, s)
    same = lambda w, v, s, v2, s2: list(s) == list(s2) and all(b in e for b, e in zip(v2, equiv(w, v, s)))

    def teacher_marks(w, v, s):
        """the teacher's writing of the same reading, so one convention is learned"""
        d = dom.get(w)
        if d:
            s2 = [int(x) for x in d[2]]
            v2 = list(d[1])
            if same(w, v, s, v2[:-1] + [v[-1]], s2):
                return v2[:-1] + [v[-1]], s2
        return v, s

    def row(t, v, s, src):
        return {
            "t": t,
            "v": "".join(v),
            "s": "".join(map(str, s)),
            "w": "-" * len(t),
            "p": "9" * len(t),
            "q": "9" * len(t),
            "d": "M",
            "src": src,
        }

    AR = re.compile("[ء-يً-ْٰٱـ]+")

    def human(txt, src):
        txt = re.sub(r"\s+", " ", txt).strip()
        T_, V, S = "", [], []
        k = 0
        words = list(AR.finditer(txt))
        marked = tot = 0
        for m in words:
            gap = txt[k : m.start()]
            T_ += gap
            V += ["-"] * len(gap)
            S += [0] * len(gap)
            k = m.end()
            L, v, s = parse(m.group())
            if not L:
                return None
            tot += len(L)
            marked += sum(x != "-" for x in v) + sum(c in "اويىآ" for c in L)
            v, s = teacher_marks(L, v, s)
            v = E.fix(L, v, s)
            T_ += L
            V += v
            S += s
        gap = txt[k:]
        T_ += gap
        V += ["-"] * len(gap)
        S += [0] * len(gap)
        return row(T_, V, S, src) if tot and marked / tot > 0.8 else None

    def cut(r, n=178):
        while len(r["t"]) > n:
            c = r["t"].rfind(" ", 0, n)
            if c < 1:
                return
            yield {k: (x[:c] if k in "tvswpq" and k != "src" and k != "d" else x) for k, x in r.items()}
            r = {k: (x[c + 1 :] if k in "tvswpq" and k != "src" and k != "d" else x) for k, x in r.items()}
        if r["t"]:
            yield r

    out = open(d + "extra.jsonl", "w")
    n = collections.Counter()

    def put(r, k=1):
        for _ in range(k):
            out.write(json.dumps(r, ensure_ascii=False) + "\n")
            n[r["src"]] += 1

    for f in sorted(glob.glob(d + "vd/*.usfm")):
        t = open(f, encoding="utf-8-sig").read()
        t = re.sub(r"\\f .*?\\f\*|\\x .*?\\x\*", "", t, flags=re.S)
        for v in re.findall(r"\\v \d+\S* (.*?)(?=\\v |\\c |\Z)", t, flags=re.S):
            v = re.sub(r"\\\+?\w+\*?", " ", v)
            r = human(v, "bible")
            if r:
                [put(x) for x in cut(r)]
    for l in open(d + "clartts.jsonl"):
        r = json.loads(l)
        if r["split"] == "train":
            r = human(r["text"], "clartts")
            if r:
                [put(x) for x in cut(r)]
    # single words, in the citation form: a noun without its case ending, a verb with its -a
    lem = collections.defaultdict(collections.Counter)
    inf = collections.defaultdict(set)

    def ok(L, v, s):
        return len(L) > 1 and sum(x == "-" for x in v[:-1]) - sum(c in "اويىةآ" for c in L[:-1]) <= max(1, len(L) // 3)

    for l in open(d + "ar_lexemes.jsonl"):
        i, c, L0, F, _ = json.loads(l)
        verb = c == "Q24905"
        for w in L0:
            if " " in w or not AR.fullmatch(w):
                continue
            L, v, s = parse(w)
            if not ok(L, v, s):
                continue
            if not verb and L not in KEEP and v[-1] in "aiuDK" and not (v[-1] == "K" and L[-1] not in "ةه"):
                v = v[:-1] + ["-"]
            if verb and v[-1] == "-" and L[-1] not in "اىوي":
                v = v[:-1] + ["a"]
            v, s = teacher_marks(L, v, s)
            lem[L][("".join(v), "".join(map(str, s)))] += 1 + 2 * (not verb)
        for r, g, _ in F:
            for w in r:
                if " " in w or not AR.fullmatch(w):
                    continue
                L, v, s = parse(w)
                if ok(L, v, s):
                    v, s = teacher_marks(L, v, s)
                    v = E.fix(L, v, s)
                    inf[L].add(("".join(v), "".join(map(str, s))))

    def freq(L, v, s):
        return sum(T.get((L, v[:-1] + e, s), 0) for e in "-aiu")

    amb = 0
    for L, C in lem.items():
        best = max(C, key=lambda k: (freq(L, *k), C[k]))
        amb += len(C) > 1
        put(row(L, best[0], [int(x) for x in best[1]], "lemma"), 3)
    print("lemma skeletons", len(lem), "ambiguous", amb)
    types = [(w, d) for w, d in dom.items() if d[0] >= 3 and w not in lem and len(w) > 1]
    for w, d in types:
        put(row(w, d[1], [int(x) for x in d[2]], "type"), 2)
    rest = [L for L in inf if L not in lem and dom.get(L, (0,))[0] < 3 and len(inf[L]) == 1]
    random.shuffle(rest)
    for L in rest[:120000]:
        ((v, s),) = inf[L]
        put(row(L, v, [int(x) for x in s], "form"))
    print(dict(n), len(rest))


if __name__ == "__main__":
    {"raw": step_raw, "label": step_label, "extra": step_extra}[sys.argv[1]](os.path.join(sys.argv[2], ""))
