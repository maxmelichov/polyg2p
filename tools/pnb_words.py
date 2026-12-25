"""The word list of data/rules/pnb.rules: words of Punjabi lexemes of Wikidata (CC0) that have both spellings. Shahmukhi leaves the
vowels out, Gurmukhi writes them, so the reading is that of the Gurmukhi form, with the consonants only Shahmukhi tells apart.

  python3 tools/pnb_words.py LEXEMES.jsonl TEXT_PA.txt G2P > words.txt   (the lines of [words])

LEXEMES.jsonl: the lines of latest-lexemes.json with "language":"Q58635". TEXT_PA.txt: any Gurmukhi text, only to choose the more
frequent of two words that Shahmukhi writes alike. G2P: a program built without the list,
words it reads the same are left out."""
import collections, difflib, json, re, subprocess, sys

V = 'aː iː uː eː ɛː oː ɔː ə ɪ ʊ'.split()
PH = re.compile('|'.join(sorted([v[0] + '\u0303' + v[1:] for v in V] + V + ['ʧʰ', 'ʤʱ'], key=len, reverse=True)) + r'|[pbtdʈɖkɡ][ʰʱ]|\S')
LETTER = {'ق': ('k', 'q'), 'خ': ('kʰ', 'x'), 'غ': ('ɡ', 'ɣ'), 'ذ': ('ʤ', 'z'), 'ز': ('ʤ', 'z'), 'ض': ('ʤ', 'z'), 'ظ': ('ʤ', 'z'), 'ف': ('pʰ', 'f'), 'ش': ('s', 'ʃ'),
          'ج': ('ʤ', 'ʤ'), 'ک': ('k', 'k'), 'کھ': ('kʰ', 'kʰ'), 'گ': ('ɡ', 'ɡ'), 'پھ': ('pʰ', 'pʰ')}
bare = lambda w: re.sub('[\u064b-\u0652\u0656\u0657\u0670]', '', w)
vowel = lambda p: p[0] in 'aiueoɛɔəɪʊãĩũẽõ'
long = lambda p: vowel(p) and p.endswith('ː')


def phones(ipa):
    out = []
    for p in PH.findall(ipa.replace('ˈ', '').replace('ˌ', '')):
        if p == 'ː' and out:  # a long consonant is written twice here
            out.insert(-1, out[-1].rstrip('ʰʱ'))
        else:
            out.append(p)
    out = ['ɲ' if p == 'n' and q[0] in 'ʧʤ' else p for p, q in zip(out, out[1:] + ['-'])]
    # Gurmukhi writes the glide between i and a vowel as a vowel alone
    return [q for i, p in enumerate(out) for q in ([p, 'j'] if p[0] in 'ɪiĩ' and i + 1 < len(out) and out[i + 1][0] in 'aãoõeẽ' else [p])]


def letters(word, ph):
    """The consonants that Gurmukhi may write as k kh g j ph s, after the letters of the Shahmukhi word."""
    ph, want = list(ph), [LETTER[c] for c in re.findall('.ھ?', word) if c in LETTER]
    i = 0
    for plain, own in want:
        for j in range(i, len(ph)):
            if ph[j] == own or ph[j] == plain and own != 'ʃ':
                ph[j] = own
                for k in (j - 1, j + 1):  # both halves of a long one
                    if own != plain and 0 <= k < len(ph) and ph[k] in (plain, plain.rstrip('ʰ')):
                        ph[k] = own
                i = j + 1
                break
    return ph


def stressed(ph):
    """[stress] of pnb.rules"""
    syl = [i for i, p in enumerate(ph) if vowel(p)]
    if not syl:
        return ''.join(ph)
    shape = []
    for k, i in enumerate(syl):
        end = syl[k + 1] if k + 1 < len(syl) else len(ph)
        shape.append((long(ph[i]), sum(p not in '˥˩' for p in ph[i + 1:end])))
    tone = [k for k, i in enumerate(syl) if i + 1 < len(ph) and ph[i + 1] in '˥˩']
    n = len(syl)
    if tone:
        s = tone[0]
    elif n == 2:
        (l0, c0), (l1, c1) = shape
        s = 0 if l0 and c0 > 1 else 1 if l1 and c1 or c1 > 1 else 0
    elif n > 2:
        (la, ca), (lb, cb) = shape[-3], shape[-2]
        s = n - 3 if la and ca > 1 else n - 2 if lb or cb > 1 else n - 3
    else:
        s = 0
    return ''.join(ph[:syl[s]]) + 'ˈ' + ''.join(ph[syl[s]:])


def bones(ph):
    return re.sub(r'(.)\1+', r'\1', ''.join(p[0] for p in ph if not vowel(p) and p[0] not in 'hɦjʋ˥˩').translate(str.maketrans('ɳɲŋɭ', 'nnnl')))


def main():
    lex, text, g2p = sys.argv[1:4]
    seen = collections.Counter(re.findall('[\u0a00-\u0a7f]+', open(text, encoding='utf8').read()))
    pairs = collections.defaultdict(set)
    for line in open(lex, encoding='utf8'):
        lang, _, lemma, forms = json.loads(line)
        for f in ([lemma] + [f[0] for f in forms]) if lang in ('pan', 'pnb') else []:
            if 'pa' in f and 'pnb' in f and re.fullmatch('[\u0a00-\u0a7f]+(?<![ਿੁ])', f['pa']):  # -i, -u: the spelling of the scripture
                pairs[bare(f['pnb'])].add(f['pa'])
    pairs = {w: p for w, p in pairs.items() if re.fullmatch('[\u0620-\u06d3]{2,}', w) and w[0] not in 'ںھئء'}

    for line in open(__file__.replace('words.py', 'readings.txt'), encoding='utf8'):
        w = [] if line[0] == '#' else line.split()
        pairs.update((a, {b}) for a, b in zip(w[::2], w[1::2]))

    def read(lang, words):
        run = subprocess.run([g2p, lang, '--data', 'bindings/python/python/polyg2p/data'], input='\n'.join(words) + '\n', capture_output=True, text=True, check=True)
        return dict(zip(words, run.stdout.split('\n')))
    pa, own = read('pa', sorted(set().union(*pairs.values()))), read('pnb', sorted(pairs))
    bad = collections.Counter()
    for w in sorted(pairs):
        best = sorted(pairs[w], key=lambda x: (-seen[x], x))
        if len({pa[x] for x in best}) > 1 and seen[best[0]] == seen[best[1]] and pa[best[0]] != pa[best[1]]:
            bad['two words, no text'] += 1
            continue
        ph = letters(w, phones(pa[best[0]]))
        if w[0] == 'آ' and ph[0] == 'ə':
            ph[0] = 'aː'
        mine = phones(own[w])
        if ' ' in pa[best[0]] or bones(ph) != bones(mine) or sum(long(p) and q != '˥' for p, q in zip(ph, ph[1:] + [''])) > sum(c in 'اآویےہعئؤ' for c in w) + (w[0] == 'آ'):
            bad['letters differ'] += 1
            if '-v' in sys.argv:
                print(w, best[0], ''.join(ph), own[w], file=sys.stderr)
            continue
        ipa = stressed(ph)
        if ipa == own[w]:
            bad['same'] += 1
            continue
        print(w, ipa)
    print(len(pairs), dict(bad), file=sys.stderr)


if __name__ == '__main__':
    main()
