"""align.py OUT.pkl FEAT.npz...: own GMM-HMM aligner. Phones straight from the script (consonant + vowel, the ɨ of the sixth order optional, length unknown to it),
3 states per phone, 5 ms frames, flat start, Viterbi training. OUT: per clip the words with [letter, consonant, start, end, vowel end]"""
import sys,re,pickle,time,numpy as np,numba as nb
from concurrent.futures import ThreadPoolExecutor
from geez import ROWS
VOW=["ə","u","i","a","e","ɨ","o"]
LET=re.compile("[\u1200-\u135a]")
def word(w):
    ph=[]   # phone, optional, letter, kind
    for i,ch in enumerate(w):
        o=ord(ch)-0x1200; r,v=divmod(o,8)
        if not 0<=r<len(ROWS) or ROWS[r]==".": return None
        c=ROWS[r].replace("ʷ",""); lab="ʷ" in ROWS[r] or v==7
        if v==7: v=3
        gut=c in "hʔ" 
        if gut and v==0: v=3
        if c=="ʔ":
            if v!=5 or i==0: ph.append((VOW[v],v==5,i,"v"))
            continue
        ph.append((c,c=="h",i,"c"))
        if lab: ph.append(("w",True,i,"w"))
        ph.append((VOW[v],v==5,i,"v"))
    return ph
def utt(s):
    P=[("sil",True,-1,-1,"s")]; W=[]
    for t in s.split():
        w="".join(LET.findall(t))
        if not w: continue
        if re.search("[^\u1200-\u137f\\W]",t): return None
        p=word(w)
        if not p: return None
        P+=[(a,b,len(W),i,k) for a,b,i,k in p]+[("sil",True,-1,-1,"s")]; W.append(w)
    return P,W
@nb.njit(nogil=True,cache=True)
def vit(L,st,pred,first,last):
    T=L.shape[0];S=len(st); D=np.full(S,-1e30,np.float32);
    BP=np.zeros((T,S),np.int8)
    for s in range(S):
        if first[s]: D[s]=L[0,st[s]]
    for t in range(1,T):
        N=np.empty(S,np.float32)
        for s in range(S):
            b=D[s];k=-1
            for j in range(pred.shape[1]):
                q=pred[s,j]
                if q<0: break
                if D[q]>b: b=D[q];k=j
            N[s]=b+L[t,st[s]]; BP[t,s]=k
        D=N
    b=-1e30;e=0
    for s in range(S):
        if last[s] and D[s]>b: b=D[s];e=s
    path=np.empty(T,np.int32)
    for t in range(T-1,-1,-1):
        path[t]=e
        if t and BP[t,e]>=0: e=pred[e,BP[t,e]]
    return path,b/T
def graph(P,ix):
    n=len(P); st=np.array([3*ix[p[0]]+k for p in P for k in range(3)]); pr=np.full((3*n,7),-1,np.int32)
    first=np.zeros(3*n,bool);last=np.zeros(3*n,bool)
    for j in range(n):
        pr[3*j+1,0]=3*j;pr[3*j+2,0]=3*j+1
        k=j-1;m=0
        while k>=0 and m<7:
            pr[3*j,m]=3*k+2;m+=1
            if not P[k][1]: break
            k-=1
    j=0
    while True:
        first[3*j]=True
        if not P[j][1]: break
        j+=1
    j=n-1
    while True:
        last[3*j+2]=True
        if not P[j][1]: break
        j-=1
    return st,pr,first,last
def main():
    MODEL=None
    if "--model" in sys.argv: i=sys.argv.index("--model"); MODEL=np.load(sys.argv[i+1]); del sys.argv[i:i+2]
    SAVE=None
    if "--save" in sys.argv: i=sys.argv.index("--save"); SAVE=sys.argv[i+1]; del sys.argv[i:i+2]
    U=[];X=[]
    for f in sys.argv[2:]:
        z=np.load(f); at=np.concatenate([[0],np.cumsum(z["n"])]); F=z["F"]
        for i,(s,v,r) in enumerate(zip(z["s"],z["v"],z["row"])):
            u=utt(str(s))
            if u: U.append((f,int(r),int(v),u)); X.append(F[at[i]:at[i+1]].astype("f4"))
    phones=list(MODEL["phones"]) if MODEL is not None else sorted({p[0] for u in U for p in u[3][0]}); U0=len(U); z_=[k for k,u in enumerate(U) if all(p[0] in phones for p in u[3][0])]; U=[U[k] for k in z_]; X=[X[k] for k in z_]; ix={p:i for i,p in enumerate(phones)}; nS=3*len(phones); D=39
    G=[graph(u[3][0],ix) for u in U]; print(len(U),"clips",len(phones),"phones",flush=True)
    A=np.concatenate(X); off=np.concatenate([[0],np.cumsum([len(x) for x in X])]); N=len(A); A2=np.concatenate([A,A*A,np.ones((N,1),"f4")],1)
    # flat start: every mandatory phone equally long
    lab=np.empty(N,np.int32)
    for i,(st,pr,fi,la) in enumerate(G):
        keep=np.array([3*j+k for j,p in enumerate(U[i][3][0]) if not p[1] for k in range(3)]); T=off[i+1]-off[i]
        lab[off[i]:off[i+1]]=st[keep[np.arange(T)*len(keep)//T]]
    sil=3*ix["sil"]; E=A[:,0]+0
    for i in range(len(U)):   # quiet edges are silence
        e=E[off[i]:off[i+1]]; q=np.quantile(e,.15)
        lab[off[i]:off[i+1]][e<q]=sil+np.random.default_rng(i).integers(0,3,(e<q).sum())
    M=np.zeros((nS,1,D),"f4");V=np.ones((nS,1,D),"f4");Q=np.ones((nS,1),"f4"); rng=np.random.default_rng(0)
    def est(lab,K):
        nonlocal M,V,Q
        nM=np.zeros((nS,K,D),"f4");nV=np.ones((nS,K,D),"f4");nQ=np.full((nS,K),1e-4,"f4")
        order=np.argsort(lab,kind="stable"); cut=np.searchsorted(lab[order],np.arange(nS+1))
        def one(s):
            x=A[order[cut[s]:cut[s+1]]]
            if len(x)<10*K: 
                x=np.concatenate([x,A[rng.integers(0,N,50)]]) if len(x)<20 else x
            m=M[s];v=V[s];q=Q[s]
            if m.shape[0]<K: m=np.concatenate([m+.2*np.sqrt(v),m-.2*np.sqrt(v)]);v=np.concatenate([v,v]);q=np.concatenate([q,q])/2
            for _ in range(3 if K>1 else 1):
                l=np.log(q)-.5*np.log(v).sum(1)-.5*((x*x)@(1/v).T-2*x@(m/v).T+(m*m/v).sum(1)) if K>1 else np.zeros((len(x),1),"f4")
                l-=l.max(1,keepdims=True);r=np.exp(l);r/=r.sum(1,keepdims=True); n=r.sum(0)+1e-2
                m=(r.T@x)/n[:,None]; v=np.maximum((r.T@(x*x))/n[:,None]-m*m,.02); q=n/n.sum()
            nM[s],nV[s],nQ[s]=m,v,q
        with ThreadPoolExecutor(4) as ex: list(ex.map(one,range(nS)))
        M,V,Q=nM,nV,nQ
    def align():
        K=M.shape[1]; W=np.concatenate([(M/V).reshape(-1,D),(-.5/V).reshape(-1,D),(np.log(Q)-.5*np.log(V).sum(2)-.5*(M*M/V).sum(2)).reshape(-1,1)],1).T.astype("f4")
        def one(i):
            L=(A2[off[i]:off[i+1]]@W).reshape(-1,nS,K); m=L.max(2); L=m+np.log(np.exp(L-m[...,None]).sum(2))
            return vit(L.astype("f4"),*G[i])
        with ThreadPoolExecutor(4) as ex: return list(ex.map(one,range(len(U))))
    plan=[1]*8+[2]*3+[4]*3+[8]*4+[16]*4
    if MODEL is not None: M,V,Q=MODEL["M"],MODEL["V"],MODEL["Q"]; plan=[]; R=align()
    for it,K in enumerate(plan):
        t=time.time(); est(lab,K); R=align(); lab=np.concatenate([G[i][0][p] for i,(p,_) in enumerate(R)]); print(it,K,"score/frame",round(float(np.mean([s for _,s in R])),3),round(time.time()-t,1),"s",flush=True)
    if SAVE: np.savez(SAVE,M=M,V=V,Q=Q,phones=np.array(phones))
    O=[]
    for (f,r,v,(P,Wd)),(p,sc) in zip(U,R):
        ph=p//3; cuts=np.flatnonzero(np.diff(ph))+1; seg=[(ph[a],a,b) for a,b in zip(np.r_[0,cuts],np.r_[cuts,len(ph)])]
        W=[(w,[]) for w in Wd]; silat=[]
        for j,a,b in seg:
            q=P[j]
            if q[4]=="s": silat.append((a,b)); continue
            W[q[2]][1].append((q[3],q[4],q[0],a,b))
        O.append(dict(file=f,row=r,spk=(f,v),words=W,sil=silat,score=float(sc)))
    pickle.dump(O,open(sys.argv[1],"wb"))
main()
