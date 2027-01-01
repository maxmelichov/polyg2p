"""text2.py: the letter model as it would ship: trained on every recorded word and the grammar labels; the lists are never training data"""
import sys; sys.argv=["text.py"]
from text import *
import text
def big(h):
    class B(M):
        def __init__(s): super().__init__(h)
    return B
fq=pickle.load(open("../amtext/freq.pkl","rb"))
d=pickle.load(open("comb.pkl","rb")); ws=list(tgt)
# grammar labels also for frequent words of free text, so that the verb patterns are known beyond the recorded words
ex=[w for w,c in sorted(fq.items(),key=lambda x:-x[1])[:60000] if w not in tgt and 2<len(w)<13 and b(w)] ; n0=len(tgt)
for w in ex:
    if all("\u1200"<=c<="\u135a" for c in w):
        e=enc(w)
        if e:
            t={i:(float(l)*.96+.02,.6) for i,(l,r) in label2(w).items() if not FIN(w,i)}
            if t: E[w]=e; tgt[w]=t
print("recorded or labelled",n0,"+ labelled frequent words",len(tgt)-n0,flush=True)
for h in(96,256):
    text.M=big(h); ms=[train(list(tgt),s,12) for s in range(3)]; P=[predict(m,allw) for m in ms]; d[f"F{h}"]={w:sum(p[w] for p in P)/3 for w in allw}; torch.save([m.state_dict() for m in ms],f"gru{h}.pt"); print(h,"done",sum(p.numel() for p in ms[0].parameters()),flush=True)
d["freq"]={w:fq.get(w,0) for w in allw}; pickle.dump(d,open("comb2.pkl","wb"))
