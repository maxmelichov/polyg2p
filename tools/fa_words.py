# /// script
# requires-python = ">=3.10"
# ///
"""Isolated Persian words for tools/train_reader.py --words: the most common reading, without the ezafe, of every word seen twice
in the rows of tools/fa_align.py (bucket 0 is not read).   usage: uv run tools/fa_words.py ROWS.jsonl WORDS.jsonl"""
import json,os,collections,sys
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from fa_align import OWN
R=collections.defaultdict(collections.Counter)
for l in open(sys.argv[1]):
    r=json.loads(l)
    if r["k"]==0: continue
    t=r["t"]; i=0
    while i<len(t):
        if t[i] not in OWN: i+=1; continue
        j=i
        while j<len(t) and (t[j] in OWN or t[j]=="‌"): j+=1
        w=t[i:j]; c,v,g=r["c"][i:j],list(r["v"][i:j]),r["g"][i:j]
        if w[-1]!="ه" and v[-1]=="e": v[-1]=""
        if v[-1]=="ye": v[-1]=""
        if c[-1]=="iy" and v[-1]=="": c=c[:-1]+["i"]
        if w[-1] == "‌": pass
        R[w][(tuple(c),tuple(v),g)]+=1
        i=j
n=0
with open(sys.argv[2],"w") as f:
    for w,c in R.items():
        (lab,k)=c.most_common(1)[0]
        if sum(c.values())<2 and len(w)>3: continue
        for _ in range(1 if sum(c.values())<20 else 2):
            f.write(json.dumps({"t":w,"c":list(lab[0]),"v":list(lab[1]),"g":lab[2],"k":1},ensure_ascii=False)+"\n"); n+=1
print(n)
