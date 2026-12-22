"""Convert a silero-stress simple accentor (MIT, https://github.com/snakers4/silero-stress, accentor-bel.pt / accentor-ukr.pt)
to the flat file read by src/stress_ngram.rs.

usage: stress_ngram_export.py DIR_WITH_THE_UNZIPPED_PT OUT.bin

The archive is read as plain data: the pickle opcodes are listed, never executed, and no code from the archive runs.
Layout (little endian): b"PGNS", u32 grams, u32 dim, f32 scale, f32 zero point, u32 unk row, u32 layers, u32 exceptions,
u32 hash seed, (u32 rows, u32 cols) per layer, u32 hash per n-gram (sorted), i8 grams*dim, per layer f32 weights then f32 bias,
u32 hash per exception word (sorted), u8 stressed vowel per exception.
"""
import glob, os, pickletools, struct, sys
import numpy as np

VOWELS = "аоуіыэеёюяєиї"


def h32(s, seed):
    """FNV-1a 64 over UTF-8, folded to 32 bits (same as stress_ngram.rs)"""
    h = 0xCBF29CE484222325 ^ seed
    for b in s.encode():
        h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return (h >> 32) ^ (h & 0xFFFFFFFF)


def ints_after_strings(path, start):
    """(string, [ints]) pairs in file order after the opcode that `start` accepts"""
    on, last, nums = False, None, []
    for op, a, _ in pickletools.genops(open(path, "rb").read()):
        if not on:
            on = start(op.name, a)
        elif op.name == "BINUNICODE":
            if last is not None and nums:
                yield last, nums
            last, nums = a, []
        elif op.name in ("BININT1", "BININT2", "BININT") and last is not None:
            nums.append(a)
    if last is not None and nums:
        yield last, nums


def main():
    src, out = sys.argv[1:3]
    root = next(d for d in glob.glob(os.path.join(src, "*")) if os.path.isdir(d))
    st = lambda i, t="<f4": np.frombuffer(open(f"{root}/.data/{i}.storage", "rb").read(), t)
    scale, zero = float(st(0)[0]), float(st(1)[0])
    emb = st(2, "i1").reshape(-1, 16)
    grams = {}
    for s, n in ints_after_strings(f"{root}/.data/ts_code/0/data.pkl", lambda o, a: o == "GLOBAL" and "restore_type_tag" in a):
        if s.startswith("Dict[") or len(grams) == len(emb):
            break
        grams[s] = n[0]
    assert sorted(grams.values()) == list(range(len(emb))), "every row needs its n-gram"
    exc = {s: n[0] for s, n in ints_after_strings(f"{root}/accentor_models/accentor", lambda o, a: o == "BINUNICODE" and a == "exceptions") if len(n) == 2}
    layers, d, i = [], emb.shape[1], 3
    while os.path.exists(f"{root}/.data/{i}.storage"):
        a, b = sorted((st(i), st(i + 1)), key=len, reverse=True)
        layers.append((a.reshape(len(b), d), b))
        d, i = len(b), i + 2
    # the first seed without a collision, among the n-grams and among the exceptions
    seed = next(s for s in range(1000) if all(len({h32(x, s) for x in t}) == len(t) for t in (grams, exc)))
    hs = {g: h32(g, seed) for g in grams}
    order = sorted(grams, key=hs.get)
    rows = np.array([grams[g] for g in order])
    eh = sorted((h32(w, seed), sum(c in VOWELS for c in w[:k])) for w, k in exc.items())
    with open(out, "wb") as f:
        f.write(b"PGNS" + struct.pack("<IIffIIII", len(order), emb.shape[1], scale, zero, order.index("UNK"), len(layers), len(eh), seed))
        for w, b in layers:
            f.write(struct.pack("<II", *w.shape))
        f.write(np.array([hs[g] for g in order], "<u4").tobytes())
        f.write(emb[rows].tobytes())
        for w, b in layers:
            f.write(w.astype("<f4").tobytes() + b.astype("<f4").tobytes())
        f.write(np.array([h for h, _ in eh], "<u4").tobytes() + bytes(k for _, k in eh))
    print(f"{out}: {len(order)} n-grams, {len(eh)} exceptions, {os.path.getsize(out)} bytes")


if __name__ == "__main__":
    main()
