"""labels of root consonants of verb forms, from the templates of the engine's verb table (grammar; roots from text counts): word -> {letter: long} where every reading agrees"""
import collections
from pathlib import Path
from geez import ROWS
V=["ə","u","i","a","e","_","o"]; T=[l.rstrip("\n").split("\t") for l in open(Path(__file__).parents[2]/"src/am_verbs.tsv") if l[0]!="#"]
def split(ch):
    r,v=divmod(ord(ch)-0x1200,8)
    if not 0<=r<len(ROWS) or ROWS[r]==".": return None
    c=ROWS[r]; lab="ʷ" in c; c=c.replace("ʷ","")
    if v==7: lab=True;v=3
    v=V[v]
    if c in "hʔ" and v=="a": v="ə/a"
    return c,lab,v
pre={};end={};after=set();no=set();roots=collections.defaultdict(set);tm=[]
d=lambda x:"" if x=="-" else x
for t in T:
    if t[0]=="P": pre[t[1]]=[d(x) for x in t[2].split(" ")]
    elif t[0]=="E": end[t[1]]=[(x.split(":")[0].lstrip("w"),x.split(":")[1].replace("!","")) for x in t[2].split(" ") if ":" in x]
    elif t[0]=="S": after={d(x) for x in t[1].split(" ")}
    elif t[0]=="X": no=set(t[1].split(" "))
    elif t[0]=="R":
        for r in t[2].split(" "): roots[tuple(r.split("."))]|=set(t[1])
    elif t[0]=="T": tm.append((t[1],set(t[2]),t[3],t[4].split(" "),t[5]))
ok=lambda a,b:a==b or b in a.split("/")
def label(w):
    if w in no: return {}
    S=[split(c) for c in w]
    if None in S: return {}
    R=[]
    for name,types,p,slots,e in tm:
        for x in pre[p]:
            if not w.startswith(x): continue
            i=len(x)
            if i+len(slots)>len(w): continue
            rad={};lon={};good=True
            for j,sl in enumerate(slots):
                c,lab,v=S[i+j]; last=j==len(slots)-1
                if sl[0].isdigit():
                    k=int(sl[0]); rad[k]=c; lon[i+j]=sl.endswith("!"); want=sl[1:].rstrip("!")
                    if want and not ok(v,want) or not want and not last: good=False;break
                elif w[i+j]!=sl: good=False;break
            if not good: continue
            r=tuple(rad[k] for k in sorted(rad))
            if not roots.get(r,set())&types: continue
            rest=w[i+len(slots):]; v=S[i+len(slots)-1][2]
            if slots[-1].endswith(tuple("əuiaeo_!")) and slots[-1][1:]: g=rest in after or any(ok(v,a) and rest.startswith(b) and rest[len(b):] in after for a,b in end[e])
            else: g=any(ok(v,a) and rest.startswith(b) and rest[len(b):] in after for a,b in end[e])
            if g: R.append(lon)
    if not R: return {}
    out={}
    for i in set().union(*R):
        if all(i in r and r[i]==R[0].get(i) for r in R): out[i]=R[0][i]
    return out
if __name__=="__main__":
    from geez import *
    for w in "ይሰብራል ይፈልጋል ነበር ብለዋል መፈለግ መስበር ተናገረ ገልጸዋል".split(): print(w,label(w))
    S,_=load(); g={}
    for s in ("armbruster-verbs","words"):
        C=collections.Counter()
        for w,gs in S[s].items():
            if len(gs)>1: continue
            m=next(iter(gs))
            for i,l in label(w).items(): C[(l,m[i])]+=1
        print("template labels against",s,":",{("long" if a else "short")+" there "+("long" if b else "short"):n for (a,b),n in C.items()})
