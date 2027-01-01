"""data/de_english.tsv: English words in German text, read in German sounds (src/de.rs). The words are more frequent in English than in German
(wordfreq, used to choose them only) and none of tools/de_english/drop.txt; the reading is that of polyg2p for English, converted; hand.tsv by hand.

    cd tools/de_english && G2P=<a g2p without the table> uv run --no-project --with wordfreq python ../de_english.py 0   # writes table.tsv
"""
import re,subprocess,os,sys
from wordfreq import top_n_list,word_frequency as F
H=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/'; D=H+'bindings/python/python/polyg2p/data'
drop=set(open('drop.txt').read().split())
de=[w for w in top_n_list('de',60000) if w.isalpha() and w.isascii() and len(w)>1]
END=r'(al|ion|ions|ent|ents|ant|iv|ung|isch|ismus|or|ors|us|um|is|as|os|a|o|ieren|en)$'
extra=open('extra.txt').read().split()
c=[w for w in de if F(w,'en')>4*F(w,'de') and not re.search(END,w) and w not in drop]
c=[w for w in dict.fromkeys(c+extra) if w not in drop]
r=lambda l,ws:subprocess.run([os.environ.get('G2P',H+'target/release/g2p'),l,'--data',D],input='\n'.join(ws)+'\n',capture_output=True,text=True).stdout.split('\n')
V='aeiouɑæɐɚɛɜɪɔəʊʌᵻ'
def conv(w,p,gb):
    p=p.replace('ˈ','ˈ')
    if 'ˈ' not in p:
        p=p.replace('ˌ','ˈ',1) if 'ˌ' in p else re.sub(f'([{V}])',r'ˈ\1',p,count=1)
    # flap: t or d from the British reading
    if 'ɾ' in p:
        td=[x for x in re.findall('[tdʦʣ]',gb)]; us=re.findall('[tdʦʣɾ]',p); 
        it=iter(us); k=0; q=''
        for ch in p:
            if ch in 'tdʦʣɾ':
                if ch=='ɾ': ch=(td[k] if len(td)==len(us) else ('t' if 't' in w else 'd'))
                k+=1
            q+=ch
        p=q
    for a,b in [('ᵻ','ɪ'),('ɜːɹ','œɾ'),('ɜː','œɾ'),('ɚɹ','əɹ'),('ɔːɹ','oːɾ'),('ɑːɹ','ɑːɾ'),('ɛɹ','ɛːɾ'),('ɪɹ','iːɾ'),('ʊɹ','uːɾ'),('aɪɚ','aɪɜ'),('aʊɚ','aʊɜ'),('ɚ','ɜ'),
                ('oʊ','oː'),('eɪ','ɛɪ'),('ɔɪ','ɔø'),('ɑː','ɑː' if False else 'ɔ'),('ɔː','ɔ'),('æ','ɛ'),('ʌ','a'),('ɐ','ə'),('w','v'),('θ','s'),('ð','z')]:
        if a=='ɑː': p=re.sub('ɑː(?!ɾ)','ɔ',p); continue
        p=p.replace(a,b)
    p=re.sub('oːɾ(?=[^ˈˌaɑeɛiɪoɔøœuʊyʏəɜ])','ɔɾ',p); p=p.replace('hv','v')
    p=re.sub('(?<![ːaeɪ])i(?![ː])','iː',p)
    # r: ɾ after a consonant, r before a vowel elsewhere
    p=re.sub('(?<=[bpdtkɡfsʃzvʤʧ])ɹ','ɾ',p); p=re.sub('ɾ(?=[ˈˌ]?[aɛɪʊəɔiuo])(?<![bpdtkɡfsʃzvʤʧ]ɾ)','r',p); p=p.replace('ɹ','r')
    dv=dict(zip('bdɡvzʒʤʣ','ptkfsʃʧʦ')); q=list(p); i=len(q)-1
    while i>=0 and q[i] in 'bdɡvzʒʤʣptkfsʃʧʦ': q[i]=dv.get(q[i],q[i]); i-=1
    p=''.join(q); p=re.sub('dɾ','dɾ',p)
    for a,b in dv.items(): p=re.sub(a+'(?=[ptkfsʃʧʦ])',b,p)
    return p.replace('ts','ʦ')
hand=dict(l.rstrip("\n").split("\t") for l in open("hand.tsv"))
out=[]
dee=r('de',c)
for w,u,g,x in zip(c,r('en-us',c),r('en-gb',c),dee):
    if w in hand: continue
    if u and ' ' not in u:
        y=conv(w,u,g)
        if y!=x: out.append((w,y,x))
out+=[(w,y,'') for w,y in hand.items()]
open('table.tsv','w').write(''.join(f'{w}\t{y}\n' for w,y,_ in out))
print(len(c),len(out),''.join(sorted(set(''.join(y for _,y,_ in out)))))
print('; '.join(f'{w} {y}<{x}' for w,y,x in out[:int(sys.argv[1])]))
