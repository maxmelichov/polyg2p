import json,sys,collections
d=json.load(open('cand.json')); per=json.load(open(sys.argv[1])) if len(sys.argv)>1 else d['per']
L=collections.defaultdict(list)
for l,ws in per.items():
    for w in ws:
        if w in d['n']: L[w].append(l)
open('../../data/english_in.tsv','w').write("# English words in other languages (src/english_in.rs, made by tools/english_in/): word, its English sounds, the languages that read it so.\n"+''.join(f"{w}\t{d['n'][w]}\t{' '.join(L[w])}\n" for w in sorted(L)))
print(len(L),sum(map(len,L.values())))
