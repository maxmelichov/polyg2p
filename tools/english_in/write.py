import json,sys,collections
d=json.load(open('cand.json')); per=json.load(open(sys.argv[1])) if len(sys.argv)>1 else d['per']
L=collections.defaultdict(list)
for l,ws in per.items():
    for w in ws:
        if w in d['n']: L[w].append(l)
# Afrikaans and Estonian have no frequency list: the words of five or more languages, without those of their own (read by hand)
OWN={'af':'an as bad beer by here my of room see son steel sweet tree wind gas had half in is land party state sale have name same style stories war wake he sub week was over so use were is hole note rate spring water word wild wonder tower pure ban long man dog chinese','et':'an and as see too all hell side sale he sub gas area or of us my hate me pass pure till tool soon read sure is number'}
for w in L:
    if len(L[w])>=5 or w in ('weekend','design','software'):
        L[w]+=[l for l in ('af','et') if w not in OWN[l].split()]
open('../../data/english_in.tsv','w').write("# English words in other languages (src/english_in.rs, made by tools/english_in/): word, its English sounds, the languages that read it so.\n"+''.join(f"{w}\t{d['n'][w]}\t{' '.join(L[w])}\n" for w in sorted(L)))
print(len(L),sum(map(len,L.values())))
