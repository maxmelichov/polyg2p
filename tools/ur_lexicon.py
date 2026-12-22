# /// script
# requires-python = ">=3.10"
# ///
"""Urdu lexicon for the training rows of the reading model: readings of Urdu words from the Hindi spelling of the same word.

DIR has  icorp/ur.txt icorp/hi.txt  running text of IndicCorpV2 (CC0)        cv/ur.txt cv/hi.txt  Common Voice sentences (CC0)
         wikidata/hindustani_{lemmas,forms}.tsv  Urdu - Hindi spelling pairs of Wikidata lexemes (CC0)
         aksharantar/{urd,hin}/*_train.json      romanised words (CC0 / CC BY 4.0; the Dakshina rows, CC BY-SA, are left out):
                                                 only to rank candidates, and Hindi word forms
         fa/words.jsonl                          Persian words with their reading (tools/fa_words.py, from HomoRich, CC0)
Out: ur/urfreq.json, ur/hiwords.tsv (Hindi words read by src/hi.rs), ur/wd.json, ur/cand.jsonl (matches by consonant skeleton,
aligned letter by letter), ur/other.json (Persian loans).

usage: G2P_CLI=target/release/g2p uv run tools/ur_lexicon.py DIR"""
import collections
import hashlib
import json
import math
import multiprocessing as mp
import os
import random
import re
import subprocess
import sys
import unicodedata

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ur_align import *  # noqa: E402,F403

B = sys.argv[1]

# word counts and the readings of the Hindi words
U=collections.Counter()
for f in (B+"/icorp/ur.txt",B+"/cv/ur.txt"):
    for l in open(f,encoding="utf8",errors="ignore"):
        for w in re.findall("[ء-ۓۂۃً-ٰٗ]+",l):
            w=norm(w)
            if w and all(c in LETTERS for c in w): U[w]+=1
H=collections.Counter()
for f in (B+"/icorp/hi.txt",B+"/cv/hi.txt"):
    for l in open(f,encoding="utf8",errors="ignore"):
        for w in re.findall("[ऀ-ॣॱ-ॿ]+",l): H[unicodedata.normalize("NFC",w)]+=1
print("urdu types",len(U),"tokens",sum(U.values()),"hindi types",len(H),sum(H.values()))
json.dump(U.most_common(),open(B+"/ur/urfreq.json","w"),ensure_ascii=False)
extra=set()
for x in open(B+"/aksharantar/hin/hin_train.json",encoding="utf8"):
    r=json.loads(x)
    if r["source"]!="Dakshina": extra.add(unicodedata.normalize("NFC",r["native word"]))
for w in extra: H[w]+=0
hw=[w for w in H if len(w)<30]
out=subprocess.run([os.environ["G2P_CLI"],"hi","--words"],input="\n".join(hw)+"\n",capture_output=True,text=True).stdout.split("\n")
with open(B+"/ur/hiwords.tsv","w") as f:
    for w,p in zip(hw,out): f.write(f"{w}\t{H[w]}\t{p}\n")
print(len(hw))

# Hindi candidates
U = dict(U.most_common())
# wikidata pairs (CC0)
pairs=set()
for f in ("hindustani_lemmas","hindustani_forms"):
    for l in list(open(f"{B}/wikidata/{f}.tsv",encoding="utf8"))[1:]:
        c=l.rstrip("\n").split("\t"); u=re.match('"(.*)"@',c[1]).group(1); h=re.match('"(.*)"@',c[2]).group(1)
        us,hs=u.split(),h.split()
        if len(us)==len(hs):
            for a,b in zip(us,hs): pairs.add((unicodedata.normalize("NFC",a),unicodedata.normalize("NFC",b)))
        elif len(us)==1: pairs.add((u,h.replace(" ","")))
hw=sorted({h for _,h in pairs})
ph=dict(zip(hw,subprocess.run([os.environ["G2P_CLI"],"hi","--words"],input="\n".join(hw)+"\n",capture_output=True,text=True).stdout.split("\n")))
wd={};bad=0;badl=[]
MARK={"َ":"ə","ِ":"ɪ","ُ":"ʊ"}
for u,h in sorted(pairs):
    w=norm(u)
    if not w or any(c not in LETTERS for c in w): continue
    r=align(w,phones(ph[h]))
    if r is None or r[1]>1.5: bad+=1; badl.append((u,h,ph[h])); continue
    wd.setdefault(w,[]).append((r[1],h,"".join(spell(w,r[0])),r[0]))
print("wikidata pairs",len(pairs),"aligned types",len(wd),"bad",bad); print(badl[::max(1,len(badl)//40)])
# hindi candidates by key
K=collections.defaultdict(list)
for l in open(B+"/ur/hiwords.tsv",encoding="utf8"):
    h,n,p=l.rstrip("\n").split("\t")
    if n=="0": continue
    p=tuple(map(sys.intern,phones(p))); K[key_p(p)].append((h,int(n),p,sum(t=='aː' for t in p),sum(t in LONG or t in SHORT for t in p),sum(1 for t in p if t.endswith('ʰ'))))
R=collections.defaultdict(list)
for x in open(B+"/aksharantar/urd/urd_train.json",encoding="utf8"):
    r=json.loads(x)
    if r["source"]!="Dakshina" and U.get(norm(r["native word"]),0)>=3: R[norm(r["native word"])].append(r["english word"])
def rom(p):
    M={"ə":"a","aː":"aa","ɪ":"i","iː":"ee","ʊ":"u","uː":"oo","eː":"e","ɛː":"ai","oː":"o","ɔː":"au","~":"n","q":"q","x":"kh","ɣ":"gh","c":"ch","ɟ":"j","ʃ":"sh","ʈ":"t","ɖ":"d","ɽ":"r","ɾ":"r","ʋ":"w","ɡ":"g","j":"y","ʒ":"zh","ŋ":"n","ɲ":"n","ɳ":"n"}
    o=""
    for t in p:
        a=t.endswith("ʰ"); b=t.rstrip("ʰ"); o+=M.get(b,b)+("h" if a else "")
    return o
def nr(s):
    s=s.lower()
    for a,b in (("ee","i"),("oo","u"),("aa","a"),("ph","f"),("v","w"),("c","k"),("kh","k"),("q","k"),("gh","g"),("z","j"),("ay","ai")): s=s.replace(a,b)
    return re.sub(r"(.)\1",r"\1",s)
def lev(a,b):
    d=list(range(len(b)+1))
    for i,x in enumerate(a,1):
        p,d[0]=d[0],i
        for j,y in enumerate(b,1): p,d[j]=d[j],min(d[j]+1,d[j-1]+1,p+(x!=y))
    return d[-1]
targets=[w for w,n in U.items() if n>=3]
print("targets",len(targets))
def one(w):
    if len(w)<2: return None
    c=[]
    lo=sum(ch in "آ" for ch in w)+sum(ch=="ا" for ch in w[1:]); hi=lo+(w[0]=="ا")+sum(ch in "عہی" for ch in w); asp=w.count("ھ")
    lets=len(w)-asp
    for h,n,p,na,nv,nh in K.get(key_u(w),()):
        if na>hi or na<lo-1 or nh!=asp and not(nh>asp and "ف" in w or "خ" in w): continue
        if len(p)>2*lets+2: continue
        r=align(w,p)
        if r is None or r[1]>0.35*len(w)+.5: continue
        s="".join(spell(w,r[0]))
        rs=min((lev(nr(rom(p)),nr(e))/max(len(e),1) for e in R.get(w,())),default=None)
        c.append((round(r[1],2),n,h,s,None if rs is None else round(rs,3),r[0]))
        if len(c)>300: break
    if not c: return None
    c.sort(key=lambda x:x[0]+(x[4] if x[4] is not None else .3)*4-.12*math.log(x[1]+1))
    return json.dumps({"w":w,"n":U.get(w,0),"c":c[:6],"r":R.get(w,[])[:4]},ensure_ascii=False)
if True:
    ctx=mp.get_context("fork"); hit=cov=0
    with ctx.Pool(3) as pool, open(B+"/ur/cand.jsonl","w") as out:
        for w,r in zip(targets,pool.imap(one,targets,chunksize=40)):
            if r: hit+=1; cov+=U[w]; out.write(r+"\n")
    print("hit",hit,"token cover",cov/sum(U.values()))
json.dump({w:sorted(v,key=lambda x:x[0]) for w,v in wd.items()},open(B+"/ur/wd.json","w"),ensure_ascii=False)

# Persian loans
FA=collections.defaultdict(collections.Counter)
for l in open(B+"/fa/words.jsonl",encoding="utf8"):
    r=json.loads(l); w=norm(r["t"].replace("‌",""))
    if "‌" in r["t"]: continue
    M={"A":"aː","?A":"aː","?":"","?i":"iː","?o":"ʊ","?u":"uː","an":"","i":"iː","iy":"iːj","yi":"jiː","y":"j","u":"uː","o":"ʊ","v":"ʋ","j":"ɟ","C":"c","S":"ʃ","Z":"ʒ","r":"ɾ","g":"ɡ","q":None,"":""}
    p=[]
    for ch,c,v,g in zip(r["t"],r["c"],r["v"],r["g"]):
        if ch in("غ","ق"): x="ɣ" if ch=="غ" else "q"
        else: x=M.get(c,c)
        if c=="an": x=""; 
        if x: p+= re.findall(".ː?",x)*(2 if g=="1" else 1)
        if v: p.append({"a":"ə","e":"ɪ","o":"ʊ","ye":"ɪ"}[v])
        if c=="an": p+=["ə","n"]
    if r["t"].endswith("ه") and p and p[-1]=="ɪ": p[-1]="aː"
    if w and w not in FA or True: FA[w][tuple(p)]+=1
fa={}
for w,c in FA.items():
    if w not in U: continue
    r=align(w,list(c.most_common(1)[0][0]))
    if r and r[1]<1.5: fa[w]=("".join(spell(w,r[0])),r[0])
json.dump({"fa": fa}, open(B + "/ur/other.json", "w"), ensure_ascii=False)
