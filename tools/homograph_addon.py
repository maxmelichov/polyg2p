"""Add a small bag3 network for new table words to an existing `en_homograph.g2p` (v3) without touching the network that is there.

The output is BASE's tensors byte for byte, then the add-on's (prefix `addon.`), and the header key `addon`: {first_row, config}. The base
network decides the words it was trained for, the add-on the words appended to data/en_homograph.tsv after them. CKPT is a checkpoint of
tools/train_homograph3.py over the whole table (the earlier words help it to learn); only its rows from the first new one on are written.
With --parity the add-on's logits are compared with the Rust engine's (`en_homograph --logits`) on the sentences of --cases.

usage: homograph_addon.py BASE.g2p CKPT.pt OUT.g2p --d 32 --hidden 128 --buckets 32768 [--parity DATA_DIR --cases FILE.tsv]
"""
import argparse, json, os, struct, subprocess, sys
import numpy as np, torch

HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.join(HERE, "..")
sys.path.insert(0, HERE)
import train_homograph3 as S  # noqa: E402
import train_homograph as T  # noqa: E402
import en_homograph_bench as bench  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("base"); ap.add_argument("ckpt"); ap.add_argument("out")
    ap.add_argument("--d", type=int, required=True); ap.add_argument("--hidden", type=int, required=True); ap.add_argument("--buckets", type=int, required=True)
    ap.add_argument("--parity"); ap.add_argument("--cases")
    a = ap.parse_args()
    table = T.load_table(os.path.join(ROOT, "data", "en_homograph.tsv"))
    raw = open(a.base, "rb").read(); n = struct.unpack("<I", raw[4:8])[0]; head, data = json.loads(raw[8:8 + n]), raw[8 + n:]
    names = [f"{w}\t{r}" for w, r, *_ in table]; first = len(head["readings"])
    assert head["features"] == "v3" and "addon" not in head and head["readings"] == names[:first], "the base file's rows must be the first rows of the table"
    sd = torch.load(a.ckpt); emb = sd["emb.weight"][:a.buckets].float()
    scale = emb.abs().amax(1).clamp(min=1e-8) / 127.0
    q = torch.round(emb / scale[:, None]).clamp(-127, 127).to(torch.int8)
    blobs, off = [data], len(data)
    for name, t in (("emb.weight", q), ("emb.weight.scale", scale), ("emb.pad", sd["emb.weight"][a.buckets]), ("l1.weight", sd["l1.weight"]), ("l1.bias", sd["l1.bias"]),
                    ("out.weight", sd["out.weight"][first:]), ("out.bias", sd["out.bias"][first:])):
        b = t.numpy().tobytes() if t.dtype == torch.int8 else t.float().numpy().astype("<f4").tobytes()
        head["tensors"].append({"name": "addon." + name, "shape": list(t.shape), "offset": off, **({"dtype": "i8"} if t.dtype == torch.int8 else {})})
        blobs.append(b); off += len(b)
    head["readings"] = names
    head["addon"] = {"first_row": first, "config": {"d": a.d, "h": a.hidden, "n_buckets": a.buckets, "n_out": len(names) - first}}
    hj = json.dumps(head, ensure_ascii=False).encode("utf8")
    with open(a.out, "wb") as f:
        f.write(b"G2PT" + struct.pack("<I", len(hj)) + hj)
        for b in blobs:
            f.write(b)
    print("wrote", a.out, os.path.getsize(a.out) / 1e6, "MB")
    if not a.parity:
        return
    sd["emb.weight"] = torch.cat([q.float() * scale[:, None], sd["emb.weight"][a.buckets:]])
    model = S.Bag(len(table), a.d, a.hidden, a.buckets); model.load_state_dict(sd); model.eval()
    its = [(w, s, x, y) for w, _r, s, x, y, _m in bench.read_cases(a.cases) if names.index(next(k for k in names if k.startswith(w + "\t"))) >= first]
    units = T.rust_units([i[1:] for i in its], a.parity)
    rust = subprocess.run([os.path.join(ROOT, "target", "release", "en_homograph"), "--logits", "--data", a.parity], input="".join(f"{s}\t{x}\t{y}\n" for _, s, x, y in its),
                          capture_output=True, text=True, check=True).stdout.split("\n")
    worst = same = 0
    for (w, *_), u, line in zip(its, units, rust):
        ids = np.full((1, S.NF), a.buckets, dtype=np.int64); f = S.v3_ids(u[1], u[0], a.buckets); ids[0, :len(f)] = f
        with torch.no_grad():
            lg = model(torch.from_numpy(ids))[0]
        pl = [float(lg[i]) for i, r in enumerate(table) if r[0] == w]; rl = [float(x.rsplit(":", 1)[1]) for x in line.split(" ")]
        worst = max(worst, max(abs(x - y) for x, y in zip(rl, pl))); same += int(np.argmax(rl) == np.argmax(pl))
    print(f"parity: {len(its)} sentences, max |logit diff| {worst:.2e}, argmax agreement {same}/{len(its)}")


main()
