# /// script
# requires-python = ">=3.10"
# ///
"""Training rows of the Urdu reading model (tools/train_reader.py) from the files of tools/ur_lexicon.py:
  - Hindi sentences written in Urdu letters: Hindi keeps apart what Urdu writes alike (میں mẽ / mɛ̃, اس ɪs / ʊs, کیا kjaː / kɪjaː);
  - Urdu sentences with the readings of the lexicon and of tools/ur_readings.txt; ambiguous and unknown words are null (not trained);
  - isolated words.
Out: ur/rows.jsonl, ur/words.jsonl, ur/ur-read.tsv (the shipped word list).   usage: uv run tools/ur_rows.py DIR [--words-only]"""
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

U=dict(json.load(open(B+"/ur/urfreq.json")))
wd=json.load(open(B+"/ur/wd.json")); other=json.load(open(B+"/ur/other.json"))
C={}
for l in open(B+"/ur/cand.jsonl",encoding="utf8"):
    r=json.loads(l); C[r["w"]]=r
HN={}
for l in open(B+"/ur/hiwords.tsv",encoding="utf8"):
    h,n,p=l.rstrip("\n").split("\t")
    if int(n): HN[h]=int(n)
best=collections.defaultdict(lambda:9.)
for w,r in C.items():
    for x in r["c"]: best[x[2]]=min(best[x[2]],x[0])
DBL=re.compile(r"([bcdfgjklmnpqrstz])\1|chch|cch|tth|shsh")
def score(w,x,rr):
    cost,n,h,s,rs,lab=x
    v=cost+(rs if rs is not None else .3)*4-.12*math.log(n+1)+1.5*(cost-best[h])
    if rr:
        d=any(DBL.search(e) for e in rr); g=any(z[2] for z in lab)
        v+= -.25 if d and g else .25 if d!=g else 0
    return v
lex={}
for w,r in C.items():
    c=sorted(((score(w,x,r["r"]),x) for x in r["c"]),key=lambda t:t[0])
    top=c[0]; alts=[x for v,x in c[1:] if v-top[0]<.45 and x[3]!=top[1][3] and x[1]*8>top[1][1] and x[0]-top[1][0]<.35]
    lex[w]=(top[1][3],[tuple(z) for z in top[1][5]],"cand",bool(alts),top[1][0])
for w,(s,lab) in other["fa"].items():
    if w not in lex: lex[w]=(s,[tuple(z) for z in lab],"fa",False,.5)
for w,v in wd.items():
    # the most frequent Hindi spelling among equal costs; a word with several readings keeps the ambiguity
    v=sorted(v,key=lambda x:x[0]-.12*math.log(HN.get(x[1],0)+1))
    alts={x[2] for x in v if HN.get(x[1],0)*8>HN.get(v[0][1],0)}
    prev=lex.get(w)
    lex[w]=(v[0][2],[tuple(z) for z in v[0][3]],"wd",len(alts)>1 or bool(prev and prev[3]),v[0][0])
print("lexicon",len(lex),collections.Counter(v[2] for v in lex.values()),"ambiguous",sum(v[3] for v in lex.values()),"token cover",sum(U[w] for w in U if w in lex)/sum(U.values()))

MAN={}
for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "ur_readings.txt"),encoding="utf8"):
    if l[0]!="#" and l.strip():
        w,r=l.split(); w=norm(w); a=align(w,readings(r),True); MAN[w]=("".join(spell(w,a[0])),a[0])
# words whose reading depends on the sentence: Hindi spells them apart, the label comes from there
HOMO=set("میں اس ان کیا بنا کل سن بل سر کس گر دن لو لوں دور اور ادھر چین ملک عالم کی کے کن بن ہوں سو پر تو جو دو کو نہ اسی انہی اسے ملی کٹ پیر میل بیر کھلا چھپا دکھا سنا بنے جس تھے بیت کم گل پل تک رہ".split())
for w,(s,lab) in MAN.items(): lex[w]=(s,lab,"man",False,0.)
AMB={w for w,v in lex.items() if v[3]}|(HOMO)
# the word list of the engine (data/ur-read.tsv): words with one reading, in the sounded spelling
with open(B + "/ur/ur-read.tsv", "w", encoding="utf8") as f:
    for w, (_, lab, _, _, cost) in sorted(lex.items()):
        if len(w) > 1 and w not in AMB and cost < 1.2:
            f.write(w + "\t" + "".join((ch if WRITE_C[c] == "=" else WRITE_C[c]) + WRITE_V[v] + ("ّ" if g else "") for ch, (c, v, g) in zip(w, lab)) + "\n")
    f.write("چھ\tچھۓ\n")  # six: its vowel has no letter
if "--words-only" in sys.argv:
    sys.exit()
# Hindi word -> Urdu word and label
inv={}
def offer(h,w,cost,lab):
    v=math.log(U.get(w,0)+1)-7*cost
    if h not in inv or inv[h][0]<v: inv[h]=(v,w,lab)
for w,r in C.items():
    for x in r["c"]: offer(x[2],w,x[0],[tuple(z) for z in x[5]])
for w,v in wd.items():
    for x in v: offer(x[1],w,x[0]-.3,[tuple(z) for z in x[3]])
json.dump({h:(w,lab if w in AMB or w not in lex else lex[w][1]) for h,(v,w,lab) in inv.items()},open(B+"/ur/inv.json","w"),ensure_ascii=False)
print("hindi words",len(inv),{h:inv[h][1:] for h in ("में","मैं","है","इस","उस","क्या","किया","कि","की","और","मुल्क","दिन","नहीं")})
def k(t): return int(hashlib.sha256(t.encode()).hexdigest(),16)%5
rng=random.Random(1); st=collections.Counter()
P={"।":"۔",",":"،","?":"؟",";":"؛","|":"۔"}
# letters for a Hindi word without a known Urdu spelling: enough to write the sentence, its labels stay null
DEV=dict(zip("कखगघङचछजझञटठडढणतथदधनपफबभमयरलवशषसह", "ک کھ گ گھ ن چ چھ ج جھ ن ٹ ٹھ ڈ ڈھ ن ت تھ د دھ ن پ پھ ب بھ م ی ر ل و ش ش س ہ".split()))
DEV.update({"ा":"ا","ी":"ی","े":"ے","ै":"ے","ो":"و","ौ":"و","ू":"و","आ":"آ","अ":"ا","इ":"ا","उ":"ا","ई":"ای","ऊ":"او","ए":"اے","ऐ":"اے","ओ":"او","औ":"او","ं":"ن","ँ":"ں"})
def letters(h):
    w="".join(DEV.get(c,"") for c in unicodedata.normalize("NFD",h).replace("क\u093c","ق").replace("ज\u093c","ज").replace("ड\u093c","ड"))
    return re.sub("ے(?=.)","ی",w)
RARE=("मैं","उस","उन","उसे","उन्हें","क्या","उसी")
def hindi(path,cap,loose=False):
    """loose: up to a third of the words may be unknown (null labels), only sentences with one of RARE."""
    seen=set(); n=0
    for l in open(path,encoding="utf8",errors="ignore"):
        l=unicodedata.normalize("NFC",l.strip())
        if not 15<len(l)<400 or l in seen: continue
        seen.add(l)
        for s in re.split(r"(?<=[।?!|])\s+",l):
            if re.search(r"[0-9०-९A-Za-z]",s) or not 10<len(s)<200: continue
            t=[];lab=[];tot=ok=0
            for m in re.finditer(r"[ऀ-ॣ॰-ॿ]+|[^ऀ-ॣ॰-ॿ]",s):
                x=m.group()
                if re.match(r"[ऀ-ॣ॰-ॿ]",x):
                    tot+=1
                    if x not in inv:
                        w=letters(x)
                        if not loose or not w or any(c not in LETTERS for c in w): break
                        t.append(w); lab+=[(None,None,0)]*len(w); continue
                    ok+=1
                    _,w,la=inv[x]
                    if w in lex and w not in AMB: la=lex[w][1]
                    if len(la)!=len(w): break
                    t.append(w); lab+=la
                else:
                    x=P.get(x,x); t.append(x); lab+=[("",)*2+(0,)]*len(x)
            else:
                T="".join(t)
                if " " in T and (not loose or 1.5*ok>tot>ok):
                    yield T,lab,"hi"; n+=1
                    if n>=cap: return
def urdu(path,cap):
    seen=set(); n=0
    for l in open(path,encoding="utf8",errors="ignore"):
        for s in re.split(r"(?<=[۔؟!])\s*",norm(l.strip())):
            s=s.strip()
            if not 10<len(s)<200 or s in seen or re.search(r"[0-9۰-۹٠-٩A-Za-z]",s): continue
            seen.add(s); lab=[];ok=tot=0
            for m in re.finditer("["+"".join(LETTERS)+"]+|.",s):
                x=m.group()
                if x[0] in LETTERS:
                    tot+=len(x)
                    if x in lex and x not in AMB: lab+=lex[x][1]; ok+=len(x)
                    else: lab+=[(None,None,0)]*len(x)
                else: lab+=[("","",0)]
            if tot and ok/tot>.7:
                yield s,lab,"ur"; n+=1
                if n>=cap: return
with open(B+"/ur/rows.jsonl","w",encoding="utf8") as f:
    for g in (hindi(B+"/icorp/hi.txt",170000),hindi(B+"/cv/hi.txt",20000),urdu(B+"/cv/ur.txt",20000),urdu(B+"/icorp/ur.txt",170000)):
        for T,lab,src in g:
            assert len(T)==len(lab)
            f.write(json.dumps({"t":T,"c":[x[0] for x in lab],"v":[x[1] for x in lab],"g":"".join(str(x[2]) for x in lab),"k":k(T),"src":src},ensure_ascii=False)+"\n"); st[src]+=1
print(st)
# news text has few sentences with مَیں "I" and میں "in" together: templates with random words of the list
MAI=("میں",[("=","",0),("ɛː","",0),("~","",0)])
MEN=("میں",[("=","",0),("eː","",0),("~","",0)])
def rd(w): return (w,lex[w][1] if w in lex and w not in AMB else [(None,None,0)]*len(w))
def templates(n):
    nouns=[w for w,(_,_,_,_,c) in lex.items() if w not in AMB and c<1 and 2<len(w)<9 and U.get(w,0)>300]
    one="رہتا ہوں|رہتی ہوں|کام کرتا ہوں|کام کرتی ہوں|پڑھتا ہوں|پڑھتی ہوں|جا رہا ہوں|جا رہی ہوں|رہوں گا|جاؤں گا|جاؤں گی|تھا|تھی|ہوں|بیٹھا ہوں|بیٹھی ہوں|سوتا ہوں|دیکھتا ہوں|لکھ رہا ہوں|گیا تھا|گئی تھی|آیا ہوں|پیدا ہوا تھا|نہیں رہتا|نہیں جاتا".split("|")
    he="رہتا ہے|رہتی ہے|رہتے ہیں|کام کرتا ہے|کام کرتے ہیں|گیا|گئے|ہے|ہیں|تھا|تھی|تھے|پڑھتی ہے|نہیں ہے".split("|")
    for _ in range(n):
        N=lambda: [rd(w) for w in rng.sample(nouns,rng.choice((1,1,2)))]
        v=lambda x: [rd(w) for w in rng.choice(x).split()]
        w=rng.randrange(9)
        t=([MAI,*N(),MEN,*v(one)] if w<3 else [MAI,rd("نے"),*N(),MEN,*N(),rd("دیکھا")] if w==3 else [*N(),MEN,MAI,*v(one)] if w==4
           else [rng.choice((rd("وہ"),rd("ہم"),rd("یہ"),*N())),*N(),MEN,*v(he)] if w<7 else [MAI,*N(),MEN,*v(one),rd("اور"),rd("وہ"),*N(),MEN,*v(he)] if w==7
           else [*N(),rd("نے"),rd("کہا"),rd("کہ"),MAI,*N(),MEN,*v(one)])
        T=" ".join(x for x,_ in t); la=[]
        for x,l in t: la+=l+[("","",0)]
        yield T+"۔",la,"hi"

# more of the words that the sentence decides, for a second short training (--init)
with open(B+"/ur/rows2.jsonl","w",encoding="utf8") as f:
    old=[l for l in open(B+"/ur/rows.jsonl",encoding="utf8")]
    f.writelines(l for l in old if '"src": "hi"' in l)
    f.writelines(rng.sample([l for l in old if '"src": "ur"' in l],30000))
    for g in (hindi(B+"/cv/hi.txt",20000,True),hindi(B+"/icorp/hi.txt",60000,True),templates(8000)):
        for T,lab,src in g:
            f.write(json.dumps({"t":T,"c":[x[0] for x in lab],"v":[x[1] for x in lab],"g":"".join(str(x[2]) for x in lab),"k":k(T),"src":src},ensure_ascii=False)+"\n"); st["loose"]+=1
print(st)
with open(B+"/ur/words.jsonl","w",encoding="utf8") as f:
    n=0
    for w,(s,lab,src,amb,c) in lex.items():
        if len(w)>1 and c<1.2:
            for _ in range(3 if src in("man","wd") else 1):
                f.write(json.dumps({"t":w,"c":[x[0] for x in lab],"v":[x[1] for x in lab],"g":"".join(str(x[2]) for x in lab),"k":1,"src":src},ensure_ascii=False)+"\n"); n+=1
print("words",n)
