"""score.py [--final] BIN...: one table over the hand-marked words, names and verb tables with a single reading; the last letter without vowel is not counted"""
import sys,pickle,re,collections
from geez import load,run,ours
a=sys.argv[1:]; final="--final" in a; a=[x for x in a if x!="--final"]
S,_=load(final); G=collections.defaultdict(set)
for s in S:
    if s!="novel":
        for w,g in S[s].items(): G[w]|=g
G={w:next(iter(g)) for w,g in G.items() if len(g)==1}
fq=pickle.load(open("../amtext/freq.pkl","rb")); AU=pickle.load(open("comb2.pkl","rb"))["AU"]
rec={w for w in G if max([x[2] for x in AU.get(w,{}).values()],default=0)>=3}
FIN=lambda w,i:i==len(w)-1 and (ord(w[i])-0x1200)%8==5
P={b:{w:ours(w,p) for w,p in run(b,list(G)).items()} for b in a}; ok=[w for w in G if all(P[b][w] for b in a)]
for nm,W in(("all",ok),("recorded 3+ times",[w for w in ok if w in rec]),("not recorded 3 times",[w for w in ok if w not in rec]),("frequent, 100+ uses",[w for w in ok if fq.get(w,0)>=100])):
    for b in a:
        tp=fp=fn=r=rw=0
        for w in W:
            I=[i for i in range(1,len(w)) if not FIN(w,i)]; x=[P[b][w][i] for i in I]; y=[G[w][i] for i in I]
            tp+=sum(p and q for p,q in zip(x,y)); fp+=sum(p and not q for p,q in zip(x,y)); fn+=sum(q and not p for p,q in zip(x,y)); r+=x==y; rw+=(x==y)*fq.get(w,0)
        print(f"{nm:22}{b:12} words {len(W):5} precision {tp/(tp+fp):.1%} recall {tp/(tp+fn):.1%} words all right {r/len(W):.1%} by use {rw/max(1,sum(fq.get(w,0) for w in W)):.1%}")
