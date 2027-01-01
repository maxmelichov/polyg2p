import json,sys,os,re,hashlib
sys.argv_=sys.argv; OLD,NEW=sys.argv[1:3]
from neutral import run,H
sys.path.insert(0,H+'tools'); os.environ['G2P_CLI']=NEW; import eval_acc as E
E.SRC=os.environ['WIKIPRON']
test=lambda w:int(hashlib.sha256(w.encode()).hexdigest(),16)%5==0
d=json.load(open('cand.json')); per={l:[w for w in ws if w in d['n']] for l,ws in d['per'].items()}
out={}; log={}
cons=lambda s:re.sub('[^bcdfhjklmnprstvwxzçðŋɡʁɾʃʒʤʧʦʣθʋɫ]','',s)
LOANS_IN='pl hu cs sk hr sl ro'.split(); LOANS={x.split()[0] for x in open(H+'data/english_loans.txt') if x.strip() and x[0]!='#'}
bare=lambda s:re.sub('[ˈˌːʲ]','',s)
for l,ws in per.items():
    o,n=run(OLD,l,ws),run(NEW,l,ws); g={}
    try: g=E.load_gold(l)
    except Exception as e: print(l,'no gold',e)
    keep=[];native=[];same=0;good=[]
    for w,a,b in zip(ws,o,n):
        if a==b or cons(a)==cons(b) and E.edit(bare(a),bare(b))<=(1 if len(w)<9 else 2) and len(w)>3 or l in LOANS_IN and w in LOANS: same+=1; continue
        k=[x for x in (w,w.capitalize()) if x in g and not test(x)]
        if k:
            gs={E.collapse(x,l) for x in g[k[0]]}; da=min(E.edit(E.collapse(a,l),x) for x in gs); db=min(E.edit(E.collapse(b,l),x) for x in gs)
            if da<=db: native.append(w); continue
            good.append((w,a,b,'|'.join(gs)))
        keep.append((w,a,b))
    out[l]=[w for w,_,_ in keep]; log[l]=keep
    print(f"{l}: {len(ws)} cand, {same} same, native {len(native)}: {' '.join(native[:40])}\n   better by gold {len(good)}; "+'; '.join(f'{w} {a}>{b}|{x}' for w,a,b,x in good[:12])+"\n   "+'; '.join(f'{w} {a}>{b}' for w,a,b in keep[::max(1,len(keep)//28)]))
json.dump(out,open('keep.json','w'))
