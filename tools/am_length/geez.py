"""geez.py BIN... [--final] [--list N] [--src S]: long consonants against the geminated word lists of geezorg/data (CC BY-SA 4.0, measuring only).
bucket 0 of sha256(word) % 5 is never read into a score or list unless --final (once, at the end; logged in final.log)"""
import hashlib,os,re,sys,subprocess,collections,openpyxl,time
from pathlib import Path
D=Path(os.environ.get("GEEZ","../geez"))
b=lambda w:int(hashlib.sha256(w.encode()).hexdigest(),16)%5
LET=re.compile("[\u1200-\u135a\u1380-\u138f]")
def parse(m):
    m=m.replace("\u135e","\u135f"); w="";g=[]
    for c in m:
        if c=="\u135f":
            if g:g[-1]=True
        elif LET.match(c): w+=c; g.append(False)
        else: return None
    return (w,tuple(g)) if len(w)>1 else None
def load(final=False):
    S=collections.defaultdict(lambda:collections.defaultdict(set)); n0=collections.Counter()
    def add(s,m):
        x=parse(m.strip())
        if x:
            if (b(x[0])==0)==final: S[s][x[0]].add(x[1])
            else: n0[s]+=1
    for l in open(D/"ArmbrusterVerbs-Geminated-20081118.txt",encoding="utf-8-sig"):
        if l[0]=="#" or l.startswith("Simple"): continue
        for f in l.rstrip("\n").split("\t")[:9]: add("armbruster-verbs",f)
    wb=openpyxl.load_workbook(D/"AmharicGemination-20150711.xlsx")
    for name,sh in zip(("words","names","novel"),wb):
        for r in list(sh.iter_rows(values_only=True))[1:]:
            if len(r)>1 and r[1]: add(name,str(r[1]))
    for l in open(D/"FikerIskeMakaber-20090131.txt",encoding="utf-8-sig"): add("novel",l)
    return S,n0
ROWS="h l h m s r s ʃ kʼ kʷʼ kʼ kʷʼ b v t tʃ h hʷ n ɲ ʔ k kʷ h hʷ w ʔ z ʒ j d d dʒ ɡ ɡʷ . tʼ tʃʼ pʼ sʼ sʼ f p".split()
T=re.compile(r"(tʃ|dʒ|ts|[bvdfhjklmnprstwzɡʃʒɲŋ])(ʷ?)(ʼ?)(ʷ?)(ː?)")
def cons(w):
    out=[]
    for i,ch in enumerate(w):
        r=(ord(ch)-0x1200)//8; c=ROWS[r].replace("ʷ","") if 0<=r<len(ROWS) else "?"
        out.append((i,c))
    return out
def ours(w,p):
    """length per letter, None if the consonants do not fit"""
    t=[(c+q,bool(l)) for c,_,q,_,l in T.findall(p.replace("ː'","'ː").replace("ːʼ","ʼː").replace("ːʷ","ʷː"))]
    g=[False]*len(w); j=0
    for i,c in cons(w):
        if c=="ʔ": continue
        if j<len(t) and t[j][0]==c: g[i]=t[j][1]; j+=1
        elif c=="h": continue
        else: return None
    return tuple(g) if j==len(t) else None
def run(B,ws,lang="am"): return dict(zip(ws,subprocess.run([B,lang],input="\n".join(ws)+"\n",capture_output=True,text=True).stdout.split("\n")))
def score(gold,pred):
    C=collections.Counter(); bad=[]
    for w,gs in gold.items():
        if len(gs)>1: C["ambiguous"]+=1; continue
        p=pred.get(w)
        if p is None: C["unaligned"]+=1; continue
        g=next(iter(gs)); C["n"]+=1; C["ok"]+=p==g; C["ok_nf"]+=p[:-1]==g[:-1]
        if p!=g: bad.append(w)
        for i,(x,y) in enumerate(zip(p,g)):
            k="F" if i==len(w)-1 else ""
            C["tp"+k]+=x and y; C["fp"+k]+=x and not y; C["fn"+k]+=y and not x
    return C,bad
def show(tag,C):
    d=lambda a,b:f"{a/max(1,b):6.1%}"
    tp,fp,fn=C["tp"],C["fp"],C["fn"]; T_,P_,N_=tp+C["tpF"],fp+C["fpF"],fn+C["fnF"]
    print(f"{tag:34} words {C['n']:5} all right {d(C['ok'],C['n'])} | not counting the last letter: all right {d(C['ok_nf'],C['n'])} precision {d(tp,tp+fp)} recall {d(tp,tp+fn)} | with it: P {d(T_,T_+P_)} R {d(T_,T_+N_)} | (ambiguous {C['ambiguous']}, not aligned {C['unaligned']})")
if __name__=="__main__":
    a=sys.argv[1:]; final="--final" in a; a=[x for x in a if x!="--final"]; N=0
    if "--list" in a: i=a.index("--list"); N=int(a[i+1]); del a[i:i+2]
    if final:
        if N: sys.exit("bucket 0 is not listed")
        open("final.log","a").write(time.strftime("%F %T ")+" ".join(a)+"\n")
    S,n0=load(final); 
    if not final: print("held back (bucket 0), entries:",dict(n0))
    for B in a:
        for s in S:
            o=run(B,list(S[s])); C,bad=score(S[s],{w:ours(w,p) for w,p in o.items()}); show(f"{Path(B).name} {s}",C)
            if N: print("   ",[(w,o[w],["".join(c+("/" if x else "") for c,x in zip(w,g)) for g in S[s][w]]) for w in bad[::max(1,len(bad)//N)]][:N])
