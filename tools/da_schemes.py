"""Danish comparison across transcription schemes (docs/results/da.md, "Two schemes in one list"): right(ours, golds, word) rewrites every gold
transcription into the signs we write, one named mapping per convention, then compares after collapse_da. A mapping looks at the gold and the spelling,
never at our reading; it adds a form and keeps the old one. on=[] is the old score. Table = "Comparison of transcription schemes",
https://en.wikipedia.org/wiki/Help:IPA/Danish; Phon = https://en.wikipedia.org/wiki/Danish_phonology.

  uv run tools/da_schemes.py WIKIPRON.tsv OURS.tsv     (word<TAB>transcription; words with sha256 % 5 == 0 are left out)"""
import os,re,sys,unicodedata
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import collapse_da as C
M=r"[^\w\s]*"; V="aeiouyæøåɛɔœɶɑɒʌəɐɪʊ"
ALL=['e','a','ae','stop','flap','syl','er','aer','vw','glide','typo','tj','nk','re']
def base(s): return unicodedata.normalize('NFD',s).replace(' ','')
def plain(s): return "".join(c for c in unicodedata.normalize('NFD',s) if not unicodedata.combining(c))
def sch(s):  # signs only the Wikipedia/Schachtenhaufen scheme has
    return bool(re.search('ɒ\u033d|ɑ\u0308|e\u031d|o\u031d|ʰ|χ|ɔ\u033d|ʁ\u031e|ʁ\u031d',s))
def ring(s): return bool(re.search('[bdɡg]',s))
def narrow(raws):  # some transcription of the word is in the scheme where [e] is /ɛ/: its own signs, or p t k for b d ɡ
    return any(sch(base(r).replace('ʰ','').replace('χ','')) or not ring(base(r)) and re.search(r'[ptk](?!ˢ|s?ʰ)',base(r)) for r in raws)
def forms(raw,w,on,raws=()):
    if not on: return {raw}
    w=w.lower(); S={base(raw)}
    def add(f):
        for x in list(S):
            y=f(x)
            for z in (y if isinstance(y,(list,set)) else [y]): S.add(z)
    def sub(f):
        n={f(x) for x in S}; S.clear(); S.update(n)
    if 'typo' in on: sub(lambda x:x.replace('ɘ','ə').replace('ɭ','l').replace('ɳ','n').replace('ɱ','m'))   # signs no Danish scheme of the table has
    if 'flap' in on: sub(lambda x:x.replace('ɾ','d'))                                   # Phon: [ɾ] = /d/ between vowels
    if 'tj' in on: add(lambda x:re.sub('t͡?(?:ç|c\u0327)|d̥?͡?ɕ|t͡ɕ|tˢj','tɕ',x)); add(lambda x:re.sub('s(t͡?|d̥?͡?)ɕ','sdj',x)); add(lambda x:x.replace('p̚','b'))   # row tjene
    if 'nk' in on: sub(lambda x:re.sub('n(?=[ɡkg])','ŋ',x))   # Phon: n before k ɡ inside a word is ŋ
    if 'stop' in on:
        # Table rows bål/dåse/gås: p t k without aspiration are b d ɡ; there is no contrast after s or at the end of a syllable (Phon)
        def st(x):
            if ring(x): # b̥ d̥ ɡ̊ are used, so bare p t k are only the neutral ones: after s, before a consonant, at the end
                x=re.sub(r'(?<=s)([ptk])(?!ˢ|s?ʰ)',lambda m:{'p':'b','t':'d','k':'ɡ'}[m[1]],x)
                return re.sub(r'([ptk])(?!ˢ|s?ʰ|̚)(?=$|[^\Waeiouyæøåɛɔœɶɑɒʌəɐɪʊʁχ])',lambda m:{'p':'b','t':'d','k':'ɡ'}[m[1]],x)
            return re.sub(r'([ptk])(?!ˢ|s?ʰ)',lambda m:{'p':'b','t':'d','k':'ɡ'}[m[1]],x) if sch(x) else x
        add(st)
        add(lambda x:x if ring(x) else re.sub(r'(?<!^)([ptk])(?!ˢ|s?ʰ|[aeiouyæøɛɔœɶɑɒʌɪʊʁχ])',lambda m:{'p':'b','t':'d','k':'ɡ'}[m[1]],x))
        add(lambda x:x if ring(x) else re.sub(r'(?<=s)([ptk])(?!ˢ|s?ʰ)',lambda m:{'p':'b','t':'d','k':'ɡ'}[m[1]],x))
        sub(lambda x:x.replace('χ','ʁ'))
    if 'a' in on and 'a' in w: add(lambda x:re.sub(r'ɛ(?=[^\w\s]*[ːˀ])','a',x)); add(lambda x:re.sub(r'ɛ','a',x) if sch(x) else x)   # Table row male: [ɛː] = /aː/, [ɛ] innovative /a/
    if 'ae' in on and 'æ' in w: add(lambda x:re.sub(r'e(?=[^\w\s̝]*[ːˀ])','ɛ',x))                    # row mæle: [eː] = /ɛː/
    if 'e' in on:   # row læst: [e] = /ɛ/, [e̝] = /e/ (list). Only a short e in a closed syllable that is spelled æ, or e before two consonants or the last one
        low=narrow(raws or [raw])
        lets=[(m[0],w[m.end():]) for m in re.finditer('[aeiouyæøåé]+',w)]
        def ok(l): return l[0][-1] in 'æeé' and (l[0][-1]=='æ' or low and re.match('d(?!s)',l[1]) is None and re.match('[^aeiouyæøåé]{2}|[^aeiouyæøåédt]$',l[1]) is not None)
        def ee(x):
            vs=list(re.finditer(rf'[{V}]{M}',x)); nuc=[m for m in vs if '\u032f' not in m[0]]
            hit=[k for k,m in enumerate(nuc) if m[0][0]=='e' and '\u031d' not in m[0] and x[m.end():m.end()+1] not in ('','ː','ˀ') and x[m.end()] not in V and not (k==0 and re.match('[bg]e',w) and len(nuc)>2)]
            if len(nuc)==len(lets): hit=[k for k in hit if ok(lets[k])]
            else: hit=[k for k in hit if any(ok(l) for l in lets) and 'i' not in w]
            out=[]
            for sel in ([hit] if len(hit)<2 else [hit]+[[k] for k in hit]):
                y=x
                for k in sorted(sel,reverse=True): y=y[:nuc[k].start()]+'ɛ'+y[nuc[k].start()+1:]
                out.append(y)
            return out
        add(ee)
    if 're' in on and re.search('r[ie]',w): add(lambda x:re.sub(r'(?<=ʁ)(\u031e?)e(?![\u031dːˀ])',r'\1ɛ',x))   # row brist, and frisk [ˈfʁesk]: /e/ after r is ɛ in ours
    if 'syl' in on:  # Phon, last rows: [ð̩ l̩ n̩ m̩] = /əð, ðə/, /əl, lə/, /ən, nə/; a doubled sonorant is the same schwa taken up
        def sy(x):
            out={x}
            for c in 'ðlnmŋ':
                n={}
                for y in list(out):
                    for m in re.finditer(rf'({c}{M})?({c})([^\w\s]*[̩̍][^\w\s]*)(({c})([^\w\s]*[̩̍][^\w\s]*))?',y):
                        d,e=bool(m[1]),bool(m[4]); cc=('n' if c in 'mŋ' else c)
                        r=[f'ə{c}ə',f'{c}ə{c}',f'ə{c}ə{c}',f'{c}ə{c}ə'] if e else ([f'{c}ə',f'ə{c}',f'{c}ə{c}',f'{c}ə{cc}',f'ə{c}ə'] if d else [f'{c}ə',f'ə{c}',f'ə{cc}'])
                        r=[z for z in r if e or (not z.startswith('ə') or re.search('e'+('[dt]' if c=='ð' else 'l' if c=='l' else 'n'),w)) and (not z.endswith('ə') or re.search(('d' if c=='ð' else 'l' if c=='l' else '[nm]' if c in 'nm' else 'ng')+'[aeiouyæøå]',w))]
                        for z in r: out.add(y[:m.start()]+z+y[m.end():])
            return out
        add(sy); add(sy)
        add(lambda x:re.sub('nnə','nənə',x)); add(lambda x:re.sub('nnəs','nənəs',x))
    if 'er' in on: add(lambda x:re.sub('ʌ(?!\u0308)','ɐ',x) if 'r' in w and x.count('ʌ')==1 else x); add(lambda x:[x[:m.start()]+'ɐ'+x[m.end():] for m in re.finditer('ʌ',x)] if 'r' in w else x); add(lambda x:re.sub('ʌ(?=$|[^ʌ])','ɐ',x) if 'r' in w else x)  # row fatter: ɐ = ʌ = ɒ̽
    if 'er' in on: add(lambda x:x.replace('ɒ\u033d','ɐ') if 'r' in w else x); add(lambda x:x.replace('ɒ\u032f\u033d','ɐ\u032f'))
    if 'vw' in on and 'v' in w: add(lambda x:re.sub(r'(?<=[ːˀ])w(?=[əɐɒ]|[ðln][^\w]*[̩̍])','v',x)); add(lambda x:re.sub(r'(?<=[ːˀ])ʊ(?!̯)','və',x)) # Phon: [w] is /v/ after a vowel; [ʊ] = /və/
    if 'vw' in on and 'g' in w: add(lambda x:re.sub(r'ʊ(?!̯)','wə',x))    # tåge: /ɡə/ > [ʊ]
    if 'glide' in on: add(lambda x:re.sub(r'(?<=[ʌɔɑæaɛe])ɪ$','jə',x)); add(lambda x:re.sub(r'(?<=[ʌɔɑæaɛe])ʊ(ˀ?)$',r'w\1',x)); add(lambda x:re.sub(r'(?<=[ː])[ɛ]$','jə',x))   # rows mig, hav; [ɪ] = /jə/
    S.add(raw)
    return S
def key(s,on):
    s=unicodedata.normalize('NFD',s)
    if 'aer' in on: s=re.sub(r'(?<!ʁ)(?<!ʁ[ˈˌ])[ɛæa](?=[^\w\s]*ː?ˀ?(ɐ|ʌ̯|ɒ\u032f))','æ',s)   # row bær: æ = ɛ before r; /ar/ is ɑː without a glide
    if 'aer' in on: s=re.sub(r'(?<!ʁ)(?<!ʁ[ˈˌ])æː?(ˀ?)ɐ(?!̯)',r'æ\1ɐ̯',s)
    return C.collapse(C.collapse_raw(s))
def right(p,raws,w,on=ALL): 
    k=key(p,on); return any(key(x,on)==k for r in raws for x in forms(r,w,on,raws))
if __name__=='__main__':
    import collections,hashlib
    rd=lambda p:[l.rstrip('\n').split('\t')[:2] for l in open(p,encoding='utf-8') if '\t' in l]
    gold=collections.defaultdict(list); us=dict(rd(sys.argv[2]))
    for w,p in rd(sys.argv[1]): gold[w].append(p)
    ws=[w for w in gold if w in us and int(hashlib.sha256(w.encode()).hexdigest(),16)%5]
    for name,on in [('old',[]),('new',ALL)]+[('new without '+k,[z for z in ALL if z!=k]) for k in ALL]:
        n=sum(right(us[w],gold[w],w,on) for w in ws); print(f'{name}: {n} of {len(ws)} ({100*n/max(1,len(ws)):.1f}%)')
