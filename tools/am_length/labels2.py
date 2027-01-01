"""labels2.py: labels.py plus letters whose length the English Wikipedia article "Amharic" (revision 1393623502) writes in its paradigms: endings, pronouns, copula, whole romanized words.
label2(w) -> {letter: (long, rule)}; conflicts between rules drop the letter"""
import re,collections
from labels import label,split,V,tm,pre,end,after,roots,ok
from geez import ROWS
o=lambda c:(ord(c)-0x1200)%8 if 0x1200<=ord(c)<0x1358 else -1   # 0 ə 1 u 2 i 3 a 4 e 5 none 6 o
def rules(w):
    n=len(w); R=[]
    core=re.sub("(ን|ም|ና|ስ|ንም|ንና)$","",w)
    for t in(w,core):
        k=len(t)
        if k>=3 and t.endswith("ቸው") and o(t[k-3])==3: R.append((k-2,1,"-aččäw"))
        if k>=3 and t.endswith("ችሁ") and o(t[k-3])==3: R.append((k-2,1,"-aččəhu"))
        if k>=4 and t.endswith("ችን") and o(t[k-3])==3: R.append((k-2,1,"-aččən"))
        if k>=4 and t[-1] in "ችቹ" and o(t[-2])==6: R.append((k-1,1,"-očč"))
        if k>=5 and t.endswith("ነት") and t not in("እምነት","ዓይነት","አይነት","ሃይማኖት") and not re.search("(እምነት|ዓይነት|አይነት|ጥናት)$",t): R.append((k-2,1,"-ənnät"))
        if k>=3 and t[-1]=="ኛ": R.append((k-1,1,"-äñña"))
        if k>=4 and t[-2]=="ኞ" and t[-1]=="ች": R.append((k-2,1,"-äñña"))
        if k>=4 and t[-2:]=="ኛው": R.append((k-2,1,"-äñña"))
        for p in("ስለዚህ","በዚህ","ለዚህ","ከዚህ","እንደዚህ","እነዚህ","ስለዚያ","በዚያ","ለዚያ","ከዚያ","እንደዚያ","እነዚያ","የዚህ","የዚያ","በዚሁ","ከዚሁ","ለዚሁ"):
            if t==p: R.append((p.index("ዚ"),1,"-zzih"))
    if re.match("(አል|አይ)",w) and w.endswith("ም") and n>=5: R.append((n-1,1,"negative -mm"))
    return R
P=re.compile(r"\{\{lang\|am\|([^}|]+)\}\}[^\u1200-\u137f\n]{0,30}?\{\{lang\|am-latn\|([^}|]+)\}\}",re.I)
def article():
    """whole words of the article: letters against the romanization"""
    T=dict(zip("b d f g h k l m n p q r s š t v w y z ž č ñ ǧ ".split(),"b d f ɡ h k l m n p kʼ r s ʃ t v w j z ʒ tʃ ɲ dʒ".split())); T.update({"ṭ":"tʼ","č̣":"tʃʼ","ṣ":"sʼ","p̣":"pʼ","t'":"tʼ"})
    out={}
    for a,b in P.findall(open("wiki_Amharic.txt").read()):
        a=a.strip();b=b.strip().lower()
        if not re.fullmatch("[\u1200-\u135a]+",a) or " " in b: continue
        cs=[(T[x],len(y)>0) for x,y in re.findall(r"(č̣|p̣|t'|[bdfghklmnpqrsštvwyzžčñǧṭṣ])(\1?)",b)]
        g={};j=0;good=True
        for i,ch in enumerate(a):
            s=split(ch)
            if not s: good=False;break
            c=s[0]
            if c=="ʔ": continue
            if j<len(cs) and cs[j][0]==c: g[i]=cs[j][1]; j+=1
            elif c=="h": continue
            else: good=False;break
        if good and j==len(cs): out[a]=g
    return out
ART=article(); ART.pop("አለ",None)
import functools
@functools.lru_cache(None)
def label2(w):
    S=collections.defaultdict(list)
    for i,l in label(w).items(): S[i].append((bool(l),"verb pattern"))
    for i,l,r in rules(w): S[i].append((bool(l),r))
    for i,l in ART.get(w,{}).items(): S[i].append((l,"article word"))
    return {i:v[0] for i,v in S.items() if len({x for x,_ in v})==1 and i>0}
if __name__=="__main__":
    from geez import load
    print(len(ART),"article words:"," ".join(w+"".join(str(i) for i,l in g.items() if l) for w,g in list(ART.items())[:70]))
    S,_=load(); C=collections.defaultdict(collections.Counter); ex=collections.defaultdict(list)
    for s in ("armbruster-verbs","words","names"):
        for w,gs in S[s].items():
            if len(gs)>1: continue
            m=next(iter(gs))
            for i,(l,r) in label2(w).items():
                C[r,l][m[i]==l]+=1
                if m[i]!=l and r!="verb pattern": ex[r].append(w)
    for (r,l),c in sorted(C.items(),key=str): print(r,"long" if l else "short","agree",c[True],"disagree",c[False],ex[r][:9] if l else "")
