"""text.py: a letter model (bidirectional GRU) that learns from what was heard: word -> length of each letter. Targets: pooled scores of tokens2.pkl (s2) and the grammar labels. Cross-fitted over word families.
Then engine + speech + text against the independent lists, buckets 1-4 (measuring, thresholds). -> comb.pkl"""
import hashlib,re,pickle,numpy as np,pandas as pd,torch,collections,sys
from sklearn.linear_model import LogisticRegression
from labels2 import label2
from labels import split
from geez import load,run,ours,b
D=pd.read_pickle("tokens2.pkl"); SD=D.s2.std()
g=D.groupby(["w","i"]).agg(s=("s2","mean"),n=("s2","size"),lab=("lab","first")).reset_index(); g["s"]/=SD
# calibration: probability from mean score and count, on positions whose length the grammar gives
k=g[g.lab.notna()]; f=lambda s,n:np.stack([s,s*np.log1p(n),np.log1p(n)],1); cal=LogisticRegression(C=10).fit(f(k.s.values,k.n.values),k.lab.astype(bool)); g["p"]=cal.predict_proba(f(g.s.values,g.n.values))[:,1]; g["A"]=cal.decision_function(f(g.s.values,g.n.values))
FIN=lambda w,i:i==len(w)-1 and (ord(w[i])-0x1200)%8==5
def family(w):
    w=re.sub("^(እንደ|ስለ|እስከ|የሚ|በሚ|ለሚ|ከሚ|የማይ|እየ|እን|አል|የ|በ|ለ|ከ|ይ|ት|ያ|ተ|አ|መ|ማ|ሲ|ቢ)","",w) if len(w)>3 else w; c=[split(x) for x in w]; return "".join(x[0] for x in c if x and x[0] not in "ʔh")[:4]
fam=lambda w:int(hashlib.md5(family(w).encode()).hexdigest(),16)%5
AU=collections.defaultdict(dict)
for w,i,p,A,n in zip(g.w,g.i,g.p,g.A,g.n): AU[w][i]=(p,A,n)
CS=sorted({x for r in "b d f k kʼ l m n ɲ p pʼ r s ʃ sʼ t tʼ tʃ tʃʼ dʒ v w j z ʒ ɡ h ʔ".split() for x in [r]}); CI={c:i+1 for i,c in enumerate(CS)}; VI={"ə":1,"ə/a":2,"u":3,"i":4,"a":5,"e":6,"_":7,"o":8}
def enc(w):
    r=[split(c) for c in w]; return None if None in r or any(x[0] not in CI for x in r) else [(CI[x[0]],VI[x[2]]+8*x[1]) for x in r]
class M(torch.nn.Module):
    def __init__(s,h=96):
        super().__init__(); s.c=torch.nn.Embedding(len(CS)+1,24,padding_idx=0); s.v=torch.nn.Embedding(20,12,padding_idx=0); s.g=torch.nn.GRU(36,h,2,batch_first=True,bidirectional=True,dropout=.3); s.o=torch.nn.Linear(2*h,1); s.d=torch.nn.Dropout(.2)
    def forward(s,c,v): return s.o(s.d(s.g(s.d(torch.cat([s.c(c),s.v(v)],-1)))[0]))[...,0]
def batch(ws):
    n=max(map(len,ws)); c=torch.zeros(len(ws),n,dtype=torch.long);v=c.clone()
    for j,w in enumerate(ws):
        for i,(a,d) in enumerate(E[w]): c[j,i]=a;v[j,i]=d
    return c,v
S,_=load(); gold={}
for s in ("words","armbruster-verbs"):
    for w,gs in S[s].items(): gold.setdefault(w,set()).update(gs)
gold={w:next(iter(x)) for w,x in gold.items() if len(x)==1}
allw=sorted(set(AU)|set(gold)); E={w:enc(w) for w in allw}; allw=[w for w in allw if E[w]]
tgt={}
for w in allw:
    t={}
    for i,(p,A,n) in AU.get(w,{}).items():
        if not FIN(w,i): t[i]=(p,n/(n+1.5))
    if b(w):
        for i,(l,r) in label2(w).items():
            if not FIN(w,i): t[i]=(float(l)*.96+.02,1.5)
    if t: tgt[w]=t
def train(ws,seed=0,ep=14):
    torch.manual_seed(seed); m=M(); o=torch.optim.AdamW(m.parameters(),2e-3,weight_decay=.01); ws=sorted(ws,key=len); B=[ws[i:i+128] for i in range(0,len(ws),128)]; sch=torch.optim.lr_scheduler.OneCycleLR(o,4e-3,total_steps=ep*len(B)); m.train()
    for e in range(ep):
        for q in torch.randperm(len(B)).tolist():
            c,v=batch(B[q]); y=torch.zeros(c.shape);z=torch.zeros(c.shape)
            for j,w in enumerate(B[q]):
                for i,(p,x) in tgt[w].items(): y[j,i]=p;z[j,i]=x
            l=(torch.nn.functional.binary_cross_entropy_with_logits(m(c,v),y,reduction="none")*z).sum()/z.sum(); o.zero_grad();l.backward();o.step();sch.step()
    return m.eval()
def predict(m,ws):
    o={}
    with torch.no_grad():
        for k in range(0,len(ws),512):
            q=ws[k:k+512]; x=m(*batch(q)).numpy()
            for j,w in enumerate(q): o[w]=x[j,:len(w)]
    return o
if __name__=="__main__":
    T={}
    for k in range(5):
        tr=[w for w in tgt if fam(w)!=k]; te=[w for w in allw if fam(w)==k]; ps=[predict(train(tr,s),te) for s in(0,1)]; T.update({w:(ps[0][w]+ps[1][w])/2 for w in te})
    eng=run("./g2p_base",allw); eng={w:ours(w,p) for w,p in eng.items()}; pickle.dump(dict(T=T,AU=dict(AU),eng=eng,gold=gold),open("comb.pkl","wb"))
    print("parameters",sum(p.numel() for p in M().parameters()),"training words",len(tgt))
    print("grammar labels, unseen families: text model agrees",np.mean([(T[w][i]>0)==l for w in allw if b(w) for i,(l,r) in label2(w).items() if not FIN(w,i) and r=="verb pattern"]).round(3))
