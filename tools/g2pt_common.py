"""Shared encoder block and G2PT writer for the context taggers (tools/train_ru.py, train_ctx.py,
train_homograph.py, train_polyphone.py). The block (pre-LayerNorm, learned positions, ReLU FFN) is what
src/tagger.rs mirrors; the G2PT layout is documented there. Moved out of the removed Hebrew trainer, unchanged."""
import json
import math
import os
import struct

import torch
import torch.nn as nn
import torch.nn.functional as F


class MHA(nn.Module):
    def __init__(self, d, heads):
        super().__init__()
        self.h = heads
        self.q = nn.Linear(d, d)
        self.k = nn.Linear(d, d)
        self.v = nn.Linear(d, d)
        self.o = nn.Linear(d, d)

    def forward(self, x, key_pad):
        B, T, D = x.shape
        h = self.h
        q = self.q(x).view(B, T, h, D // h).transpose(1, 2)
        k = self.k(x).view(B, T, h, D // h).transpose(1, 2)
        v = self.v(x).view(B, T, h, D // h).transpose(1, 2)
        att = (q @ k.transpose(-1, -2)) / math.sqrt(D // h)
        att = att.masked_fill(key_pad[:, None, None, :], float("-inf"))
        y = att.softmax(-1) @ v
        return self.o(y.transpose(1, 2).reshape(B, T, D))


class Block(nn.Module):
    def __init__(self, d, heads, ff, drop):
        super().__init__()
        self.ln1 = nn.LayerNorm(d)
        self.sa = MHA(d, heads)
        self.ln3 = nn.LayerNorm(d)
        self.ff1 = nn.Linear(d, ff)
        self.ff2 = nn.Linear(ff, d)
        self.drop = nn.Dropout(drop)

    def forward(self, x, key_pad):
        x = x + self.drop(self.sa(self.ln1(x), key_pad))
        x = x + self.drop(self.ff2(F.relu(self.ff1(self.ln3(x)))))
        return x


def write_g2pt(state_dict, header, path, int8=False):
    """Write `state_dict` after `header` (its "tensors" list is filled in) as a G2PT file; see export().
    Shared with tools/train_homograph.py."""
    sd = {k: v.detach().float().cpu().contiguous() for k, v in state_dict.items()}
    off = 0
    blobs = []
    for k, v in sd.items():
        if int8 and k.endswith(".weight") and v.dim() == 2 and not k.startswith(("emb", "pos")):
            scale = v.abs().amax(dim=1).clamp(min=1e-8) / 127.0
            q = torch.round(v / scale[:, None]).clamp(-127, 127).to(torch.int8)
            header["tensors"].append({"name": k, "shape": list(v.shape), "offset": off, "dtype": "i8"})
            b = q.numpy().tobytes()
            blobs.append(b)
            off += len(b)
            header["tensors"].append({"name": k + ".scale", "shape": [v.shape[0]], "offset": off})
            b = scale.numpy().astype("<f4").tobytes()
            blobs.append(b)
            off += len(b)
            continue
        header["tensors"].append({"name": k, "shape": list(v.shape), "offset": off})
        b = v.numpy().astype("<f4").tobytes()
        blobs.append(b)
        off += len(b)
    hj = json.dumps(header, ensure_ascii=False).encode("utf8")
    with open(path, "wb") as f:
        f.write(b"G2PT")
        f.write(struct.pack("<I", len(hj)))
        f.write(hj)
        for b in blobs:
            f.write(b)
    return os.path.getsize(path)
