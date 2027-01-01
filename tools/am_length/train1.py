"""train1.py: head on all Amharic shards (labels2), evaluated on the independent lists (buckets 1-4 only). -> tokens.pkl (score per token), pooled.pkl"""
import glob,hashlib,pickle,collections,numpy as np,pandas as pd,torch,re
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import roc_auc_score
from labels2 import label2
from geez import load,b
fs=sorted(glob.glob("out/*.npz")); Z=[np.load(f) for f in fs]
D=pd.DataFrame({k:np.concatenate([z[k] for z in Z]) for k in("w","i","clip","wi","d","pd","nd","c","score")}); D["clip"]+=np.concatenate([np.full(len(z["w"]),n*1000,"i4") for n,z in enumerate(Z)]); D["spk"]=np.concatenate([z["spk"]+n*1000 for n,z in enumerate(Z)])
X=np.concatenate([z["F"] for z in Z]).astype("f4"); D["len"]=D.w.str.len(); D["last"]=D.i==D.len-1; D["v6"]=[(ord(w[i])-0x1200)%8==5 for w,i in zip(D.w,D.i)]; D["cv"]=[(ord(w[i-1])-0x1200)%8==5 for w,i in zip(D.w,D.i)]
L={w:(label2(w) if b(w) else {}) for w in D.w.unique()}; D["lab"]=[L[w].get(i,(None,))[0] for w,i in zip(D.w,D.i)]; D["rule"]=[L[w].get(i,(None,None))[1] for w,i in zip(D.w,D.i)]
S,_=load(); G={}
for s in ("words","armbruster-verbs","names"):
    for w,gs in S[s].items(): G.setdefault(w,set()).update(gs)
D["gold"]=[bool(next(iter(G[w]))[i]) if w in G and len(G[w])==1 else None for w,i in zip(D.w,D.i)]
print("labels",D.groupby(["rule","lab"]).agg(tokens=("w","size"),words=("w","nunique")).to_string())
T=np.flatnonzero(D.lab.notna()); y=D.lab.values[T].astype(bool)
# a frequent word must not rule: weight of a position falls with its count
n=D.iloc[T].groupby(["w","i"]).w.transform("size").values; wt=1/np.sqrt(n); fold=np.array([int(hashlib.md5(w.encode()).hexdigest(),16)%5 for w in D.w.values])
torch.manual_seed(0)
def mlp(ix,y,wt,hid=256,ep=8,lr=1e-3,drop=.4):
    net=torch.nn.Sequential(torch.nn.Dropout(.1),torch.nn.Linear(384,hid),torch.nn.GELU(),torch.nn.Dropout(drop),torch.nn.Linear(hid,hid),torch.nn.GELU(),torch.nn.Dropout(drop),torch.nn.Linear(hid,1)); o=torch.optim.AdamW(net.parameters(),lr,weight_decay=.05)
    x=torch.from_numpy(X[ix]);t=torch.from_numpy(y.astype("f4"));w=torch.from_numpy((wt/wt.mean()).astype("f4")); pw=torch.tensor((wt*(~y)).sum()/(wt*y).sum(),dtype=torch.float32); N=len(ix); st=N//512*ep; sch=torch.optim.lr_scheduler.OneCycleLR(o,lr*2,total_steps=st+ep)
    net.train()
    for e in range(ep):
        for q in torch.randperm(N).split(512)[:N//512]:
            l=(torch.nn.functional.binary_cross_entropy_with_logits(net(x[q])[:,0],t[q],pos_weight=pw,reduction="none")*w[q]).mean(); o.zero_grad();l.backward();o.step();sch.step()
    net.eval(); 
    with torch.no_grad(): return lambda Q:np.concatenate([net(torch.from_numpy(q))[:,0].detach().numpy() for q in np.array_split(Q,max(1,len(Q)//50000))])
def lr(ix,y,wt): m=LogisticRegression(C=.01,max_iter=300,class_weight="balanced").fit(X[ix],y,sample_weight=wt); return lambda Q:m.decision_function(Q)
res={}
for nm,f in(("linear",lr),("mlp",mlp)):
    s=np.zeros(len(D))   # every word scored by a model that did not see that word
    for k in range(5): m=fold[T]!=k; g=f(T[m],y[m],wt[m]); q=fold==k; s[q]=g(X[q])
    res[nm]=s
def table(nm,s,sel,col,min_n=1):
    g=pd.DataFrame(dict(w=D.w[sel],i=D.i[sel],y=D[col][sel].astype(bool),s=s[sel],last=D["last"][sel],v6=D.v6[sel],cv=D.cv[sel])).groupby(["w","i"]).agg(y=("y","first"),s=("s","mean"),n=("s","size"),last=("last","first"),v6=("v6","first"),cv=("cv","first")); g=g[g.n>=min_n]
    o=f"{nm:8} {min_n}+ n={len(g)} long {g.y.sum()} AUC {roc_auc_score(g.y,g.s):.3f}"
    for p in(.9,.93,.95):
        h=g.sort_values("s",ascending=False); pr=h.y.cumsum()/np.arange(1,len(h)+1); k=np.flatnonzero(pr.values>=p); k=k[k>20]; o+=f" | R at P{p:.0%}: {h.y.iloc[:k[-1]+1].sum()/h.y.sum():.1%} (t {h.s.iloc[k[-1]]:.2f})" if len(k) else " | -"
    print(o); return g
inl=D.w.isin({w for w in L if any(r=="verb pattern" for _,r in L[w].values())})
for nm,s in res.items():
    print("== labelled positions, word not seen"); table(nm,s,D.lab.notna().values,"lab",1)
    base=D.gold.notna()&D.lab.isna()
    for t,m in(("lists, positions without a rule, inside",base&~D["last"]),("   ... last letter with vowel",base&D["last"]&~D.v6),("   ... last letter, no vowel",base&D["last"]&D.v6),("   ... inside, no full vowel after",base&~D["last"]&D.v6),("   ... inside, behind a consonant",base&~D["last"]&~D.v6&D.cv),("   ... inside, between vowels",base&~D["last"]&~D.v6&~D.cv)):
        print("==",t,int(m.sum()),"tokens")
        for k in(1,3,10): 
            if m.sum()>50: table(nm,s,m.values,"gold",k)
D["s"]=res["mlp"]; D["sl"]=res["linear"]; D.to_pickle("tokens.pkl")
