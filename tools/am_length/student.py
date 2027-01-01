"""student.py: teacher (3 recurrent nets of 256, trained by text2.py on the recordings and grammar labels) -> a window net that is table lookups: h = sum over 11 places of C[place][consonant] + V[place][vowel] (and consonant pairs), relu, 24, relu, 1"""
import sys; sys.argv=["text.py"]
from text import *
import text,time
class B(M):
    def __init__(s): super().__init__(256)
ms=[]
for sd in torch.load("gru256.pt"): m=B(); m.load_state_dict(sd); ms.append(m.eval())
fq=pickle.load(open("../amtext/freq.pkl","rb")); W=[w for w,c in sorted(fq.items(),key=lambda x:-x[1]) if 1<len(w)<16 and all("\u1200"<=c<="\u135a" for c in w)][:260000]; W=sorted(set(W)|set(AU))
for w in W: E.setdefault(w,enc(w))
W=sorted([w for w in W if E[w]],key=len); print(len(W),"words of free text, of",len(fq),flush=True); t=time.time(); P=[predict(m,W) for m in ms]; TT={w:sum(p[w] for p in P)/3 for w in W}; print("teacher",round(time.time()-t),"s",flush=True)
K=5; NC=len(CS)+3
def win(ws):
    X=[]
    for w in ws:
        e=[(NC-2,0)]*K+[(NC-2,0) if 0 else (a,v) for a,v in E[w]]+[(NC-1,0)]*K
        for i in range(len(w)): X.append([e[i+j] for j in range(2*K+1)])
    return torch.tensor(X,dtype=torch.long)
class S(torch.nn.Module):
    def __init__(s,h,full):
        super().__init__(); n=2*K+1; s.C=torch.nn.Parameter(torch.randn(n,NC,h)*.1); s.V=torch.nn.Parameter(torch.randn(n,18,h)*.1); s.full=full
        if full: s.L=torch.nn.Parameter(torch.zeros(n,NC*18,h))
        s.b=torch.nn.Parameter(torch.zeros(h)); s.a=torch.nn.Linear(h,24); s.o=torch.nn.Linear(24,1)
    def forward(s,x):
        p=torch.arange(x.shape[1]); h=(s.C[p,x[...,0]]+s.V[p,x[...,1]]).sum(1)+s.b
        if s.full: h=h+s.L[p,x[...,0]*18+x[...,1]].sum(1)
        return s.o(torch.relu(s.a(torch.relu(h))))[:,0]
d=pickle.load(open("comb2.pkl","rb")); aw=sorted(d["F256"]); 
eng={}
for nm in("g2p_base",):
    eng={w:ours(w,p) for w,p in run("./"+nm,aw).items()}
d["eng"]=eng
keep=[i for w in W for i in [w]]; Xall=win(W); y=torch.tensor(np.concatenate([np.clip(TT[w],-8,8) for w in W]),dtype=torch.float32); wt=torch.tensor(np.concatenate([np.full(len(w),min(4,1+np.log10(1+fq.get(w,0)))) for w in W]),dtype=torch.float32); Xa=win(aw)
print("letters",len(y),flush=True)
for h,full in((64,False),(128,False),(96,True)):
    torch.manual_seed(0); m=S(h,full); o=torch.optim.AdamW(m.parameters(),4e-3,weight_decay=1e-4); N=len(y); ep=6; bs=4096; sch=torch.optim.lr_scheduler.OneCycleLR(o,6e-3,total_steps=ep*(N//bs)+1); t=time.time()
    for e in range(ep):
        for q in torch.randperm(N)[:N//bs*bs].split(bs):
            z=m(Xall[q]); l=(torch.nn.functional.binary_cross_entropy_with_logits(z,torch.sigmoid(y[q]),reduction="none")*wt[q]).mean()+.01*((z-y[q])**2).mean(); o.zero_grad();l.backward();o.step();sch.step()
    with torch.no_grad(): z=m(Xa).numpy()
    k=0;R={}
    for w in aw: R[w]=z[k:k+len(w)];k+=len(w)
    d[f"S{h}{'L' if full else ''}"]=R; torch.save(m.state_dict(),f"student{h}{'L' if full else ''}.pt"); print(h,full,"parameters",sum(p.numel() for p in m.parameters()),"loss",round(l.item(),4),round(time.time()-t),"s",flush=True)
pickle.dump(d,open("comb3.pkl","wb"))
