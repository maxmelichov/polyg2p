"""Pack the weights of a model of tools/train_g2p.py: every matrix as one f32 scale a row and 8 bits a value (read by src/nn.rs), a quarter of the size.

usage: uv run --no-project --with numpy python tools/pack_g2p.py IN.g2p OUT.g2p"""
import json
import struct
import sys

import numpy as np


def main():
    b = open(sys.argv[1], "rb").read()
    n = struct.unpack("<I", b[4:8])[0]
    head, data = json.loads(b[8:8 + n]), b[8 + n:]
    out = bytearray()
    for t in head["tensors"]:
        x = np.frombuffer(data, "<f4", int(np.prod(t["shape"])), t["offset"]).reshape(t["shape"])
        out += bytes(-len(out) % 4)
        t["offset"] = len(out)
        if x.ndim == 2:
            s = np.abs(x).max(1, keepdims=True) / 127
            s[s == 0] = 1
            t["bits"] = 8
            out += s.astype("<f4").tobytes() + np.round(x / s).astype("i1").tobytes()
        else:
            out += x.tobytes()
    hj = json.dumps(head, ensure_ascii=False).encode("utf8")
    with open(sys.argv[2], "wb") as f:
        f.write(b"G2PW" + struct.pack("<I", len(hj)) + hj + out)


if __name__ == "__main__":
    main()
