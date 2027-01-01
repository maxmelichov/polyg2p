"""export.py: am_length.bin (the letter model, 8 bits) and am_heard.tsv (words whose recordings decide), thresholds frozen: recordings 1.76 with 3+ of them, model 3.0"""
import sys; sys.argv=["text.py"]
import os,text,torch,pickle,re,struct,collections,numpy as np
from text import E,enc,CS,CI,VI
from labels import split
from labels2 import label2
from geez import run,ours
OUT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"../../data/"); K=5;NC=len(CS)+3;H=128; TH_S,TH_M=1.76,3.0
src=open("student.py").read(); exec("class S"+src.split("class S")[1].split("d=pickle")[0]); m=S(H,False); m.load_state_dict(torch.load("student128.pt")); P={k:v.detach().numpy() for k,v in m.named_parameters()}
am=open(OUT+"../src/am.rs").read(); fd=am[am.index("pub fn fold(c: char)"):]; fd=fd[:fd.index("_ => c")]; FD=dict(re.findall(r"'(.)' => '(.)'",fd)); fold=lambda w:"".join(FD.get(c,c) for c in w)
tab=bytearray()
for o in range(0x158):
    s=split(chr(0x1200+o)); tab+=bytes([CI[s[0]],VI[s[2]]+8*s[1]] if s and s[0] in CI and s[0] not in "pvʒ" else [255,255])   # words with p v ʒ are foreign: not for the model
sc=max(abs(P["C"]).max(),abs(P["V"]).max())/127; qC=np.round(P["C"]/sc).astype("i1"); qV=np.round(P["V"]/sc).astype("i1")
b=P["b"].astype("<f4");a=P["a.weight"].astype("<f4");ab=P["a.bias"].astype("<f4");o=P["o.weight"][0].astype("<f4");ob=P["o.bias"].astype("<f4")
blob=b"PGAL"+bytes([K,NC,18,24])+struct.pack("<HH",H,0)+struct.pack("<ff",sc,TH_M)+bytes(tab)+qC.tobytes()+qV.tobytes()+b.tobytes()+a.tobytes()+ab.tobytes()+o.tobytes()+ob.tobytes(); open(OUT+"am_length.bin","wb").write(blob)
def model(w):
    e=[tab[2*(ord(c)-0x1200):][:2] if 0<=ord(c)-0x1200<0x158 else b"\xff\xff" for c in w]
    if any(x[0]==255 for x in e): return None
    e=[(NC-2,0)]*K+[tuple(x) for x in e]+[(NC-1,0)]*K; z=[]
    for i in range(len(w)):
        h=np.zeros(H,"i4")
        for j in range(2*K+1): c,v=e[i+j]; h+=qC[j,c].astype("i4")+qV[j,v]
        h=np.maximum(h*np.float32(sc)+b,0); u=np.maximum(a@h+ab,0); z.append(float(u@o+ob[0]))
    return z
FIN=lambda w,i:i==len(w)-1 and (ord(w[i])-0x1200)%8==5
d=pickle.load(open("comb2.pkl","rb")); AU=d["AU"]; pool=collections.defaultdict(list)
for w in AU: pool[fold(w)].append(w)
# one list entry for all spellings of a word: the spelling recorded most often decides
W=[]; 
for f,ws in pool.items():
    w=max(ws,key=lambda w:max(x[2] for x in AU[w].values())); 
    if max(x[2] for x in AU[w].values())>=3: W.append((f,w))
row=lambda c:(ord(c)-0x1200)//8
TH_N=3.0
def short(l,i): return any(l[k:k+2]=="እን" and k+2<len(l) and row(l[k+2])==row("ደ") and i-k in(1,2) for k in(0,1,2)) or i>0 and l[i]=="ጥ" and l[i-1] in "ሰወ" and i+1<len(l) and row(l[i+1])==row("ተ")
def beside(l,i):
    st=lambda k:0<=k<len(l) and row(l[k]) in [row(x) for x in "በደጀገ"]; na=lambda k:0<=k<len(l) and l[k] in "ንም"
    return st(i) and na(i-1) or na(i) and st(i+1)
ms=lambda z,w:set() if z is None else {i for i,x in enumerate(z) if i>0 and x>TH_M and not FIN(w,i) and not short(w,i) and not beside(w,i)}
eng={f:ours(f,p) for f,p in run("./g2p_base",[f for f,_ in W]).items()}; L=[];nm=0
diff=tot=0
for f,w in sorted(W):
    no={i for i,(l,r) in label2(w).items() if not l}|{i for i in range(1,len(f)) if short(f,i)}; s=set() if re.search('[\u1350-\u1357\u1268-\u126f]',f) else {i for i,x in AU[w].items() if x[1]>(TH_N if beside(f,i) else TH_S) and not FIN(w,i)}-no; z=model(f); g=ms(z,f); e={i for i,x in enumerate(eng[f] or ()) if x}
    if s-e!=g-e: L.append("".join(c+("\u135f" if i in s else "") for i,c in enumerate(f))); nm+=bool(s-e)
# frequent words of free text, not recorded: where the verb pattern has a short consonant and the model a long one, the pattern wins
fq=pickle.load(open("../amtext/freq.pkl","rb")); have={f for f,_ in W}; n0=len(L)
for w,c in sorted(fq.items(),key=lambda x:-x[1])[:60000]:
    f=fold(w)
    if f in have or not 1<len(w)<16 or not all("\u1200"<=x<="\u135a" for x in w): continue
    no={i for i,(l,r) in label2(w).items() if not l}
    g=ms(model(f),f) if no else set()
    if g&no: have.add(f); g-=no; L.append("".join(c+("\u135f" if i in g else "") for i,c in enumerate(f)))
print("frequent words where the verb pattern overrules the model",len(L)-n0); L.sort()
open(OUT+"am_heard.tsv","w").write("# Amharic words whose long consonants were measured in recordings (three or more of each), and frequent verb forms whose pattern decides against the net: U+135F behind a long letter. Made by tools/am_length; NOTICE names the recordings.\n"+"\n".join(L)+"\n")
fl=pickle.load(open("comb3.pkl","rb"))["S128"]; ks=list(fl)[:3000]; print("8 bits against float: decisions that differ",sum(ms(model(w),w)!=ms(fl[w],w) for w in ks if model(w) is not None),"of",len(ks),"words")
print("model",len(blob)//1024,"KB; words recorded 3+",len(W),"; listed",len(L),"of them with a mark",nm,"file",len(open(OUT+"am_heard.tsv","rb").read())//1024,"KB")
T=[w for w in list(fl)[:400]+[f for f,_ in W[:200]]]; open("ref_scores.tsv","w").write("".join(f"{w}\t"+" ".join(f"{x:.4f}" for x in model(w))+"\n" for w in T if model(w)))
