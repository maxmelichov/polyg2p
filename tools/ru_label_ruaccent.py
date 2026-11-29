#!/usr/bin/env python3
"""Teacher labels for the Russian context student, straight from RUAccent (turbo3.1, MIT licence).

Replaces the earlier tools/ru_distill.py input for new training runs: one pass of RUAccent's own pipeline
(`process_all`, the engine the old training labels came from) over free Russian sentences, written in the
format tools/train_ru.py reads. Only sentences that hold a homograph (or an ё-homograph) are kept, capped per word so rare
homographs are not drowned by the frequent ones. Forms in data/ru_hom_single.tsv are not homograph decisions
any more (src/ru.rs never asks the student about them): they are labelled for stress as context words but get no
`hm` entry. Rows that contain a sentence of a held-out file (--exclude) are left out.

    python3 tools/ru_label_ruaccent.py OUT.jsonl --lexdir ru_lexicon --single data/ru_hom_single.tsv \
        --sentences tatoeba.tsv:2 --sentences leipzig-sentences.txt:1 --exclude dev.tsv --cap-hom 2500 --cap-yo 15000 --max-rows 300000

--sentences FILE:COLUMN (tab separated, 0-based column of the text), repeatable. Needs `pip install ruaccent onnxruntime-gpu`
(CPU works, about 20x slower). Output: OUT.jsonl (rows) and OUT.jsonl.aug (copies where the writer's ё is spelled е and
labelled ё; append them behind the rows, so the first --heldout rows of train_ru.py are never an augmented copy).
"""
import sys, re, json, gzip, random, hashlib, unicodedata, bz2, collections
import argparse
ap = argparse.ArgumentParser()
ap.add_argument('out'); ap.add_argument('--lexdir', required=True); ap.add_argument('--single', required=True)
ap.add_argument('--sentences', action='append', required=True); ap.add_argument('--exclude', action='append', default=[])
ap.add_argument('--cap-hom', type=int, default=250); ap.add_argument('--cap-yo', type=int, default=3000); ap.add_argument('--max-rows', type=int, default=600000)
ap.add_argument('--device', default='CUDA'); A = ap.parse_args()
LX = A.lexdir.rstrip('/') + '/'
def rt(n):
    d = {}
    for l in gzip.open(LX + n, 'rt', encoding='utf8'):
        k, _, v = l.rstrip('\n').partition('\t'); d[k] = v
    return d
hom = {k: [int(x) for x in v.split(',')] for k, v in rt('homographs.tsv.gz').items()}
yo_hom = rt('yo_homographs.tsv.gz'); yo_forms = set(yo_hom.values())
single = {l.split('\t')[0] for l in open(A.single, encoding='utf8') if not l.startswith('#')}
VOW = 'аеёиоуыэюя'
def vps(w): return [i for i, c in enumerate(w) if c in VOW]
def norm(s): return ' '.join(unicodedata.normalize('NFC', s.replace('́', '')).lower().split())
excl = set()
for f in A.exclude:
    for l in open(f, encoding='utf8'): excl.add(norm(l.split('\t')[0]))
src = []
for spec in A.sentences:
    fn, _, col = spec.rpartition(':')
    for l in open(fn, encoding='utf8'):
        p = l.rstrip('\n').split('\t')
        if len(p) > int(col): src.append(p[int(col)])
print('raw sentences', len(src), flush=True)
rnd = random.Random(0); rnd.shuffle(src)
TOK = re.compile(r'[А-Яа-яЁё]+|[.,!?:;…]+')
cap_h, cap_y, maxrows = A.cap_hom, A.cap_yo, A.max_rows
cnt = collections.Counter(); pick = []; seen = set()
for s in src:
    s = unicodedata.normalize('NFC', s.replace('́', '')).replace('…', '.')
    if re.search(r'[A-Za-z0-9]', s) or len(s) > 260: continue
    n = norm(s)
    if n in excl or n in seen: continue
    toks = TOK.findall(s); words = [t.lower() for t in toks if t[0] not in '.,!?:;…']
    if not (4 <= len(words) <= 40): continue
    keys = []
    for w in set(words):
        if w in hom and w not in single and len([x for x in hom[w] if x < len(vps(w))]) > 1: keys.append(('h', w, cap_h))
        if w in yo_hom: keys.append(('y', w, cap_y))
    if not keys or all(cnt[(a, b)] >= c for a, b, c in keys): continue
    for a, b, c in keys: cnt[(a, b)] += 1
    seen.add(n); pick.append(s)
    if len(pick) >= maxrows: break
print('selected', len(pick), flush=True)
from ruaccent import RUAccent
acc = RUAccent(); acc.load(omograph_model_size='turbo3.1', use_dictionary=True, tiny_mode=False, device=A.device)
rows = []; st = collections.Counter(); fo = open(A.out, 'w', encoding='utf8'); fa = open(A.out + '.aug', 'w', encoding='utf8')
for si, raw in enumerate(pick):
    if si % 5000 == 0: fo.flush(); fa.flush()
    if si % 20000 == 0: print(si, len(rows), dict(st), flush=True)
    try: out = acc.process_all(raw)
    except Exception: st['err'] += 1; continue
    toks = TOK.findall(raw)
    wt = [t for t in toks if t[0] not in '.,!?:;…']
    aw = re.findall(r'[А-Яа-яЁё+]+', out)
    if len(aw) != len(wt) or any(a.replace('+', '').lower().replace('ё', 'е') != w.lower().replace('ё', 'е') for a, w in zip(aw, wt)):
        st['misalign'] += 1; continue
    # sentence as the Rust side builds it
    parts = []; pos = 0; info = []; k = 0
    for t in toks:
        tl = t.lower(); isp = t[0] in '.,!?:;…'
        glue = isp and parts
        if parts and not glue: pos += 1; parts.append(' ')
        if not isp: info.append((pos, tl, aw[k])); k += 1
        parts.append(tl); pos += len(tl)
    sent = ''.join(parts); n = len(sent)
    s_ = ['-'] * n; y_ = ['-'] * n; w_ = ['1'] * n; hm = []; yh = []
    for i, w, a in info:
        clean = a.replace('+', '').lower()
        if len(clean) != len(w): continue
        heavy = False
        if '+' in a:
            kk = a.index('+')
            for p in range(len(w)): s_[i + p] = '0'
            s_[i + kk] = '1'
            if w in hom and w not in single:
                v = vps(w); cands = [v[int(c)] for c in hom[w] if int(c) < len(v)]
                if len(cands) > 1 and kk in cands: hm.append([i, len(w), cands, kk]); heavy = True
        if 'е' in w and 'ё' not in w:
            for p, ch in enumerate(w):
                if ch == 'е': y_[i + p] = '1' if clean[p] == 'ё' else '0'
            if w in yo_hom: yh.append([i, len(w), 1 if 'ё' in clean else 0]); heavy = True
        if heavy:
            for p in range(len(w)): w_[i + p] = '3'
    if not hm and not yh: st['nohm'] += 1; continue
    st['rows'] += 1
    fo.write(json.dumps({'t': sent, 's': ''.join(s_), 'y': ''.join(y_), 'w': ''.join(w_), 'hm': hm, 'yh': yh, 'o': raw}, ensure_ascii=False) + '\n')
    aug = [(i, w) for i, w, a in info if 'ё' in w and w in yo_forms]
    if aug:
        t2 = [('е' if ch == 'ё' else ch) for ch in sent]; y2 = list(y_); w2 = list(w_); yh2 = list(yh)
        for i, w in aug:
            for p, ch in enumerate(w):
                if ch == 'ё': t2[i + p] = 'е'; y2[i + p] = '1'
                elif ch == 'е': y2[i + p] = '0'
                w2[i + p] = '3'
            yh2.append([i, len(w), 1])
        fa.write(json.dumps({'t': ''.join(t2), 's': ''.join(s_), 'y': ''.join(y2), 'w': ''.join(w2), 'hm': hm, 'yh': yh2, 'a': 1}, ensure_ascii=False) + '\n'); st['aug'] += 1
fo.close(); fa.close(); print('done', dict(st), flush=True)
