"""Write a trained sentence encoder as `en_context.g2p` (read by src/hg_context.rs; optional, not in the wheel).

usage: en_context_export.py CKPT.pt OUT.g2p [--ask ASK.json] [--mix M]
ASK.json: {"": default, "word": logits}: a word goes to the encoder when the small model's lead is below this.
"""
import json, os, struct, sys

import torch

HERE = os.path.dirname(os.path.abspath(__file__))


def main():
    a = sys.argv
    opt = lambda k, d: type(d)(a[a.index(k) + 1]) if k in a else d
    d = torch.load(a[1], map_location="cpu", weights_only=False)
    c, sd = d["cfg"], {k: v.float() for k, v in d["sd"].items()}
    rows = [l.rstrip("\n").split("\t")[:2] for l in open(os.path.join(HERE, "..", "data", "en_homograph.tsv"), encoding="utf8") if l.strip() and l[0] != "#"]
    head = {"magic": "G2PT", "kind": "homograph", "lang": "en", "features": "v4",
            "config": {"d": c["d"], "e": c["e"], "heads": c["heads"], "layers": c["layers"], "ff": c["ff"], "max_len": sd["enc.pos.weight"].shape[0], "n_buckets": c["nb"]},
            "mix": opt("--mix", 0.0), "ask": json.load(open(opt("--ask", ""))) if "--ask" in a else {"": 1e9}, "readings": ["\t".join(r) for r in rows], "tensors": [], "table": {}}
    blobs, off = [], 0

    def add(b):
        nonlocal off
        blobs.append(b)
        off += len(b)
        return off - len(b)

    def int8(v):
        s = v.abs().amax(1).clamp(min=1e-8) / 127
        return torch.round(v / s[:, None]).clamp(-127, 127).to(torch.int8).numpy().tobytes(), s.numpy().astype("<f4").tobytes()

    q, s = int8(sd["emb.weight"][:c["nb"]])
    head["table"] = {"weight": add(q), "scale": add(s)}
    for k, v in sd.items():
        if k.startswith(("emb.", "tag.", "mp.", "mo.")):
            continue
        n = k.replace("enc.pos.", "pos.").replace("enc.norm.", "norm.").replace("enc.enc.", "enc.")
        if v.dim() == 2 and not n.startswith("pos."):
            q, s = int8(v)
            head["tensors"].append({"name": n, "shape": list(v.shape), "offset": add(q), "dtype": "i8"})
            head["tensors"].append({"name": n + ".scale", "shape": [v.shape[0]], "offset": add(s)})
        else:
            head["tensors"].append({"name": n, "shape": list(v.shape), "offset": add(v.numpy().astype("<f4").tobytes())})
    hj = json.dumps(head, ensure_ascii=False).encode("utf8")
    with open(a[2], "wb") as f:
        f.write(b"G2PT" + struct.pack("<I", len(hj)) + hj)
        for b in blobs:
            f.write(b)
    print(a[2], os.path.getsize(a[2]))


if __name__ == "__main__":
    main()
