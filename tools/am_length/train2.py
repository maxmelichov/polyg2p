"""train2.py: variants of the head. labels of a consonant count only when both lengths occur (25+ words each); clip mean removed; second round on the model's own pooled confident words. Lists: buckets 1-4, measuring"""
import hashlib,numpy as np,pandas as pd,torch,glob,sys
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import roc_auc_score
D=pd.read_pickle("tokens.pkl"); X=np.concatenate([np.load(f)["F"] for f in sorted(glob.glob("out/*.npz"))]).astype("f4")
fold=np.array([int(hashlib.md5(w.encode()).hexdigest(),16)%5 for w in D.w.values]); torch.manual_seed(0)
cm=pd.DataFrame(X).groupby(D["clip"].values).transform("mean").values.astype("f4"); XN=X-cm
def mlp(X,ix,y,wt,hid=256,ep=6,lr=1e-3,drop=.4,seeds=2):
    nets=[]
    x=torch.from_numpy(X[ix]);t=torch.from_numpy(y.astype("f4"));w=torch.from_numpy((wt/wt.mean()).astype("f4")); pw=torch.tensor((wt*(1-y)).sum()/(wt*y).sum(),dtype=torch.float32); N=len(ix)
    for sd in range(seeds):
        torch.manual_seed(sd); net=torch.nn.Sequential(torch.nn.Dropout(.15),torch.nn.Linear(X.shape[1],hid),torch.nn.GELU(),torch.nn.Dropout(drop),torch.nn.Linear(hid,hid),torch.nn.GELU(),torch.nn.Dropout(drop),torch.nn.Linear(hid,1)); o=torch.optim.AdamW(net.parameters(),lr,weight_decay=.1); sch=torch.optim.lr_scheduler.OneCycleLR(o,lr*2,total_steps=(N//512)*ep+1); net.train()
        for e in range(ep):
            for q in torch.randperm(N)[:N//512*512].split(512):
                l=(torch.nn.functional.binary_cross_entropy_with_logits(net(x[q])[:,0],t[q]*.96+.02,pos_weight=pw,reduction="none")*w[q]).mean(); o.zero_grad();l.backward();o.step();sch.step()
        nets.append(net.eval())
    def f(Q):
        with torch.no_grad(): return np.mean([np.concatenate([n(torch.from_numpy(q))[:,0].numpy() for q in np.array_split(Q,max(1,len(Q)//50000))]) for n in nets],0)
    return f
def weights(ix,y):
    t=pd.DataFrame(dict(w=D.w.values[ix],i=D.i.values[ix],c=D.c.values[ix],y=y)); n=t.groupby(["w","i"]).w.transform("size"); w=1/np.sqrt(n)
    t["q"]=w; s=t.groupby(["c","y"]).q.transform("sum"); tot=t.groupby("c").q.transform("sum"); return (w*tot/(2*s)).clip(upper=w*8).values    # both lengths of each consonant weigh the same
def cross(X,ix,y):
    s=np.zeros(len(D)); w=weights(ix,y)
    for k in range(5): m=fold[ix]!=k; g=mlp(X,ix[m],y[m],w[m]); q=fold==k; s[q]=g(X[q])
    return s
key=D.w+"|"+D.i.astype(str)
def pool(s): 
    g=pd.DataFrame(dict(k=key,s=s)).groupby("k").s; n=g.transform("size"); return (g.transform("mean")*n/(n+1)).values,n.values
def report(nm,s):
    base=(D.gold.notna()&D.lab.isna()).values
    for t,m in(("inside",base&~D["last"]),("inside, no full vowel after",base&~D["last"]&D.v6),("last letter with vowel",base&D["last"]&~D.v6)):
        g=pd.DataFrame(dict(k=key[m],y=D.gold[m].astype(bool),s=s[m])).groupby("k").agg(y=("y","first"),s=("s","mean"),n=("s","size")); o=f"{nm:28} {t:28}"
        for k in(1,3):
            x=g[g.n>=k].sort_values("s",ascending=False); p=x.y.cumsum().values/np.arange(1,len(x)+1); o+=f" | {k}+ ({len(x)}) AUC {roc_auc_score(x.y,x.s):.3f}"
            for P in(.9,.93): j=np.flatnonzero(p>=P); j=j[j>15]; o+=f" R@{P:.0%} {x.y.values[:j[-1]+1].sum()/x.y.sum():.0%}" if len(j) else " -"
        print(o,flush=True)
def labels(both=25):
    t=D[D.lab.notna()]; c=t.groupby(["c","lab"]).w.nunique().unstack().fillna(0); good=c.index[(c.min(axis=1)>=both)]; print("consonants with both lengths:",*good,"| without:",*[f"{a}({int(c.loc[a,False])}/{int(c.loc[a,True])})" for a in c.index if a not in good]); m=(D.lab.notna()&D.c.isin(good)).values; ix=np.flatnonzero(m); return ix,D.lab.values[ix].astype(float)
if __name__=="__main__":
    report("first version (mlp)",D.s.values); ix,y=labels()
    a=cross(X,ix,y); report("balanced consonants",a); b=cross(XN,ix,y); report("clip mean removed",b); report("both",a+b)
    s=a+b; 
    for r in range(2):   # own confident words, 4+ recordings; words of the locked bucket are not used
        p,n=pool(s); lock=np.array([int(hashlib.sha256(w.encode()).hexdigest(),16)%5==0 for w in D.w.values]); free=D.lab.isna().values&(n>=4)&~lock&~(D["last"]&D.v6).values; sd=s.std(); hi=free&(p>.9*sd); lo=free&(p<-.9*sd)
        jx=np.concatenate([ix,np.flatnonzero(hi),np.flatnonzero(lo)]); jy=np.concatenate([y,np.ones(hi.sum()),np.zeros(lo.sum())]); print("round",r+2,"own labels long/short words",D.w[hi].nunique(),D.w[lo].nunique())
        s=cross(X,jx,jy)+cross(XN,jx,jy); report(f"own confident words, round {r+2}",s)
        D[f"s{r+2}"]=s
    D["s1"]=a+b; D.to_pickle("tokens2.pkl")
