"""data/english_in.tsv: English words that other languages write as they are, with one letter for each English sound (src/english_in.rs), and the languages.
    uv run --no-project --with wordfreq python neutral.py G2P_BEFORE; write.py; build; filter.py G2P_BEFORE G2P_AFTER (WIKIPRON=its tsv folder; only words with sha256 % 5 != 0 are looked at); write.py keep.json  (all in this folder)"""
from drop_lang import ok
import re,subprocess,os,sys,json
from wordfreq import top_n_list,word_frequency as F
H=os.environ.get('ROOT',os.path.dirname(os.path.abspath(__file__))+'/../../'); D=H+'bindings/python/python/polyg2p/data'
run=lambda b,l,ws:subprocess.run([b,l,'--data',D],input='\n'.join(ws)+'\n',capture_output=True,text=True).stdout.split('\n')
LANGS='nl sv da fr es it pt ca tr lt lv fi pl cs sk hr sl hu ro'.split()
V='EOIAYiyuɪʊɛæʌɒɔəɜɑ'
def neutral(w,p,gb):
    if 'ˈ' not in p:
        p=p.replace('ˌ','ˈ',1) if 'ˌ' in p else re.sub('([aeiouɑæɐɚɛɜɪɔəʊʌᵻ])',r'ˈ\1',p,count=1)
    if 'ɾ' in p:
        td=re.findall('[tdʦʣ]',gb); n=len(re.findall('[tdʦʣɾ]',p)); k=0; q=''
        for ch in p:
            if ch in 'tdʦʣɾ':
                if ch=='ɾ': ch='t' if (td[k] if len(td)==n else ('t' if 't' in w else 'd')) in 'tʦ' else 'd'
                k+=1
            q+=ch
        p=q
    if 'ɒɹ' in gb: p=p.replace('ɑːɹ','ɑːr').replace('ɔːɹ','ɑːr')  # sorry, tomorrow
    for a,b in [('ʔn̩','tən'),('n̩','ən'),('l̩','əl'),('ʦ','ts'),('ʣ','dz'),('ɜːɹ','ɜr'),('ɜː','ɜr'),('ɚɹ','ər'),('ɚ','ər'),('ɔːɹ','ɔr'),('ɑːɹ','ɑr'),('ɹ','r'),('eɪ','E'),('oʊ','O'),('aɪ','I'),('aʊ','A'),('ɔɪ','Y'),
                ('iː','I0'),('i','y'),('I0','i'),('uː','u'),('ɑː','ɒ'),('ɔː','ɔ'),('ᵻ','ɪ'),('ɐ','ə'),('a','æ'),('hw','w'),('ː','')]: p=p.replace(a,b)
    return p
# loans that are too common in other languages to be found by their frequency
FORCE='rock club clubs trend trends blog blogger cocktail country cover rocker check cool crash hacker jazz hockey punk rap show snack snowboard stick ticket underground workshop whisky brunch burnout deadline feedback freelancer hashtag hipster influencer laptop lockdown offline online podcast screenshot selfie sandwich startup touchscreen'.split()
if __name__=='__main__':
    ex=set(open('exclude.txt').read().split())
    per={}
    for l in LANGS:
        wl='sh' if l=='hr' else l
        r=float({'fr':25,'es':20,'it':20,'pt':20,'ca':20,'nl':8,'da':10,'sv':10,'ro':20}.get(l,12))
        per[l]={w for w in top_n_list(wl,40000) if len(w)>1 and re.fullmatch("[a-z]+",w) and F(w,'en')>r*F(w,wl) and F(w,'en')>3e-6 and w not in ex and ok(l,w)}
        print(l,len(per[l]),file=sys.stderr)
    for w in FORCE:
        for l in ('tr','lt','lv','fi','it','pt','es','ca'): per[l].add(w)
    ws=sorted(set().union(*per.values())); 
    for w in 'game games coach style football facebook youtube twitter download smartphone smartphones website update design manager browser streaming webcam blog live like love life house music people time software weekend'.split(): 
        if w not in ws: ws.append(w)
        for l in LANGS: per[l].add(w)
    n={w:neutral(w,u,g) for w,u,g in zip(ws,run(sys.argv[1],'en-us',ws),run(sys.argv[1],'en-gb',ws)) if u and ' ' not in u}
    json.dump({'per':{l:sorted(x) for l,x in per.items()},'n':n},open('cand.json','w'),ensure_ascii=False)
    print(len(n),''.join(sorted(set(''.join(n.values())))))
    print(' '.join(f'{w}:{n[w]}' for w in ws[::60] if w in n))
