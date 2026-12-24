"""data/one_forms.tsv: the form of 1 before a singular noun or adjective (src/slavic_num.rs), learned from the sentences of Tatoeba (CC BY 2.0 FR,
https://tatoeba.org) and, for sl, Common Voice (CC0).

ru uk be pl cs sk sr (hr bs): feminine accusatives (одну книгу, jedną godzinę, jednu minutu). A form counts when the text has its nominative in -a and
its feminine instrumental and no masculine or neuter one, or when it follows a feminine determiner in the accusative at least three times and hardly
ever a masculine one. Verbs in the first person (я рублю) and masculine nouns in -a (этот мужчина) are left out.

cs sk pl sl: every form, from the determiners that agree like 1 (ten pes, tom domě, mojega brata): a word gets the form that 90% of its determiners
have; L = after a preposition that takes the locative or the accusative (v 1 domě), G = after one with the genitive, - = elsewhere. For cs and sl
also the nouns whose endings are masculine (vlak: vlakom, vlakov) and the endings that mark such nouns, counted in the same sentences and,
for the endings of sl only, in the proceedings of the European Parliament (Europarl v7).

A fifth of the sentences (by sha256) is not read: it is for the check. What is not listed says nothing.

usage: uv run tools/one_forms.py ru=rus_sentences.tsv.bz2 ... sl=slv_sentences.tsv.bz2,cv.txt sl-endings=europarl-v7.sl-en.sl > data/one_forms.tsv
"""
import bz2
import collections
import hashlib
import re
import sys

CYR = dict(zip("абвгдђежзијклљмнњопрстћуфхцчџш", "a b v g d đ e ž z i j k l lj m n nj o p r s t ć u f h c č dž š".split()))
# ending of the accusative: nominative, feminine instrumental, masculine or neuter instrumental
FORMS = {
    "ru": {"у": ("а", "ой ей", "ом ем ём"), "ю": ("я", "ей ёй", "ем ём")},
    "uk": {"у": ("а", "ою ею", "ом ем"), "ю": ("я", "ею єю", "ем єм")},
    "be": {"у": ("а", "ой ай аю ою ей эй", "ом ем"), "ю": ("я", "яй ёй ей яю", "ем ём")},
    "pl": {"ę": ("a", "ą", "em iem")},
    "cs": {"u": ("a", "ou", "em")},
    "sk": {"u": ("a", "ou", "om")},
}
GEN = {"ru": "ыи", "uk": "иії", "be": "ыі", "pl": "yi", "cs": "yě", "sk": "ye"}
# words before a verb in the first person
VERB = {"ru": ["я"], "uk": ["я"], "be": ["я"], "pl": ["ja", "się", "nie"], "cs": ["já", "se"], "sk": ["ja", "sa"], "sr": ["ja", "se"]}
# before a masculine nominative, also one in -a: этот мужчина, ten kolega
HE = {"ru": "этот тот один мой твой наш ваш", "uk": "цей той один мій твій наш ваш", "be": "гэты той адзін мой твой наш ваш", "pl": "ten tamten jeden mój twój nasz wasz",
      "cs": "ten jeden můj tvůj náš váš", "sk": "ten jeden môj tvoj náš váš", "sr": "ovaj taj jedan moj tvoj naš vaš"}
# feminine determiners in the accusative; words before a masculine or neuter noun with the same ending
DET_A = {
    "ru": ("эту ту одну мою твою свою нашу вашу каждую всю", "этому тому одному моему твоему своему нашему вашему каждому"),
    "uk": ("цю ту одну мою твою свою нашу вашу кожну всю", "цьому тому одному моєму твоєму своєму нашому вашому кожному"),
    "be": ("гэту ту адну маю тваю сваю нашу вашу кожную усю", "гэтаму таму аднаму майму твайму свайму нашаму вашаму кожнаму"),
    "pl": ("tę tą jedną moją twoją swoją naszą waszą każdą całą", "to jedno moje twoje swoje nasze wasze każde całe"),
    "cs": ("tu jednu", "tomu jednomu mému tvému svému našemu vašemu každému toho jednoho mého tvého svého našeho vašeho každého v ve"),
    "sk": ("tú jednu moju tvoju svoju našu vašu každú", "tomu jednému môjmu tvojmu svojmu nášmu vášmu každému toho jedného môjho tvojho svojho nášho vášho každého"),
    "sr": ("jednu ovu tu moju tvoju svoju našu vašu svaku celu cijelu", "ovom tom jednom mom tvom svom našem vašem svakom ovome tome"),
}


def words(paths, lang, pattern=r"[^\W\d_]+"):
    for p in paths:
        for l in bz2.open(p, "rt", encoding="utf8") if p.endswith(".bz2") else open(p, encoding="utf8"):
            t = l.rstrip("\n").split("\t")[-1].strip().lower()
            # a fifth of the sentences is kept for the check
            if int(hashlib.sha256(t.encode()).hexdigest(), 16) % 5:
                if lang == "sr":
                    t = "".join(CYR.get(c, c) for c in t)
                yield re.findall(pattern, t)


def learn(lang, paths):
    voc, fem, masc, verb, he = (collections.Counter() for _ in range(5))
    f, m = (set(x.split()) for x in DET_A[lang])
    h = set(HE[lang].split())
    for ws in words(paths, lang):
        voc.update(ws)
        for a, b in zip(ws, ws[1:]):
            if a in f:
                fem[b] += 1
            if a in m:
                masc[b] += 1
            if a in h:
                he[b] += 1
            if a in VERB[lang]:
                verb[b] += 1
    good = set()
    for w, n in voc.items():
        if len(w) < 3 or n < 2:
            continue
        if lang == "sr":
            if w[-1] != "u":
                continue
            st = w[:-1]
            nom, first = voc[st + "a"], st + "a"
            ok = nom > voc[st] and voc[st + "e"] and voc[st + "om"] + voc[st + "ama"]
        else:
            if w[-1] not in FORMS[lang] or w.endswith("ou"):
                continue
            st = w[:-1]
            nom, fi, mi = FORMS[lang][w[-1]]
            first = st + nom
            nom = voc[first]
            a, b = (sum(voc[st + e] for e in x.split()) for x in (fi, mi))
            # ru здание, uk знанням: neuters
            if lang == "ru" and w.endswith("ию") and voc[st + "е"] or lang == "uk" and w[-1] == "ю" and voc[st + "ям"] > a:
                continue
            # without the instrumental: the genitive, and no form without an ending, which a masculine noun has
            ok = nom and (a > 10 * b or not b and nom > 1 and not voc[st] and not voc[st + "о"] and any(voc[st + e] for e in GEN[lang]))
        # к банку, к рублю: the masculine is the more common word; я рублю, nie piję: a verb
        ok = ok and voc[st] + voc[st + "ь"] + voc[st + "й"] <= nom
        if verb[w] > 1 and verb[w] >= 0.15 * n or he[first] > 1 and he[first] >= 0.02 * voc[first]:
            continue
        # (по-моему правду: a few after a masculine determiner)
        if ok and masc[w] <= 0.1 * n or fem[w] >= 3 and fem[w] > 30 * masc[w] and fem[w] >= 0.05 * n:
            good.add(w)
    out = sorted(good)
    print(f"{lang}: {len(good)} words", file=sys.stderr)
    return out


# Form of 1: words that have it before the same noun; |x only before a word in x; after ~ also pronouns of their own (to je), which count half.
ONE = {
    "cs": {"jeden": "jeden ten tento můj tvůj náš váš každý", "jedna": "jedna moje|a tvoje|a každá ta tato", "jedno": "jedno ~to toto", "jednu": "jednu tu tuto každou mou|u svou|u",
           "jednoho": "jednoho mého tvého svého našeho vašeho každého ~toho tohoto", "jednomu": "jednomu mému tvému svému našemu každému ~tomu tomuto",
           "jednom": "jednom mém tvém svém našem vašem každém ~tom tomto", "jedné": "jedné naší vaší mojí té této", "jedním": "jedním každým ~tím tímto", "jednou": "touto"},
    "sk": {"jeden": "jeden ten tento môj tvoj náš váš každý", "jedna": "jedna moja tvoja naša vaša každá tá táto", "jedno": "jedno každé ~to toto", "jednu": "jednu tú túto moju tvoju svoju našu každú",
           "jedného": "jedného môjho tvojho svojho nášho každého ~toho tohto", "jednému": "jednému môjmu svojmu nášmu každému ~tomu tomuto", "jednom": "jednom mojom tvojom svojom našom každom ~tom tomto",
           "jednej": "jednej mojej tvojej svojej našej každej tej tejto", "jedným": "jedným ~tým týmto", "jednou": "jednou mojou svojou našou každou tou touto"},
    "pl": {"jeden": "jeden ten mój twój nasz wasz każdy", "jedna": "jedna ta moja twoja nasza każda", "jedno": "jedno każde moje|ę twoje|ę swoje|ę ~to", "jedną": "jedną tę moją twoją swoją naszą każdą tą",
           "jednego": "jednego mojego twojego swojego naszego każdego ~tego", "jednemu": "jednemu mojemu twojemu swojemu naszemu każdemu", "jednym": "jednym każdym ~tym", "jednej": "jednej mojej twojej swojej naszej każdej tej"},
    "sl": {"en": "en moj tvoj naš vaš vsak njegov njihov kakšen nek noben", "ena": "ena moja tvoja naša vaša vsaka njegova njihova neka nobena", "eno": "eno vsako tisto mojo tvojo svojo našo vašo njegovo njihovo neko nobeno ~to",
           "ene": "ene vsake", "eni": "eni vsaki neki", "enega": "enega mojega tvojega svojega našega vašega vsakega njegovega nekega nobenega tega tistega", "enemu": "enemu mojemu svojemu našemu vsakemu nekemu temu",
           "enem": "enem mojem tvojem svojem našem vsakem njegovem nekem tem tistem", "enim": "enim vsakim nekim"},
}
# prepositions by the context they give, the open ones (locative or accusative) as L, and those with another case only (I D A)
PREP = {
    "cs": {"L": "v ve na o po při", "G": "od ode do z ze bez beze během kolem okolo podle u místo včetně", "": "k ke ku kvůli proti díky vůči s se před mezi nad pro za přes"},
    "sk": {"L": "v vo na o po pri", "G": "od odo do z zo bez okolo počas u podľa vedľa", "": "k ku kvôli proti vďaka voči s so pred medzi nad pre za cez"},
    "pl": {"L": "w we na o po przy", "G": "od do z ze bez dla około koło oprócz podczas wśród u obok zamiast wokół", "": "ku dzięki przeciwko między przed nad za przez"},
    "sl": {"L": "v na pri ob po o", "G": "od do iz brez blizu okoli izmed zaradi namesto sredi", "": "k h proti kljub s z pred med nad pod za čez skozi"},
}
STOP = {
    "cs": "a i nebo ani že co se si je jsem jsi jsou byl byla bylo by to ten ta tu",
    "sk": "a i alebo ani že čo sa si je som ste sú bol bola bolo by to ten tá tú",
    "pl": "a i lub ani że co się jest był była było by to ten ta nie",
    "sl": "in ali da kaj se si je sem so bil bila bilo bi to ta ne pa",
}
# endings of the other cases of a masculine noun in a consonant, of a feminine one; the forms of 1 of both
CASES = {"cs": (("em", "ů", "ům", "ovi"), ("í",), "jeden", "jedna"), "sl": (("om", "em", "ov", "ev"), ("jo",), "en", "ena")}


NEUTER = {"cs": tuple("oeěíé"), "sk": tuple("oeé"), "pl": ("o", "e", "ę", "um")}
GENITIVE = "jednoho jedné jedného jednej jednego enega ene".split()


def forms(lang, paths):
    """words, form of 1 by context and word, words that are no nouns"""
    det = {}
    for form, ws in ONE[lang].items():
        soft = False
        for w in ws.split():
            soft = soft or w[0] == "~"
            w, _, end = w.lstrip("~").partition("|")
            det.setdefault(w, []).append((form, end, soft))
    context = {w: c for c, ws in PREP[lang].items() for w in ws.split()}
    stop = set(context) | set(STOP[lang].split()) | set(det)
    voc, prep, hard, seen = (collections.Counter() for _ in range(4))
    text = list(words(paths, lang, r"[^\W\d_]+|[^\w\s]"))
    for ws in text:
        voc.update(ws)
        for a, b in zip(ws, ws[1:]):
            prep[b] += a in context
            hard[b] += any(not x[2] for x in det.get(a, ()))
    seen = collections.defaultdict(collections.Counter)
    for ws in text:
        for p, a, w in zip([""] + ws, ws, ws[1:]):
            if not w[0].isalpha() or len(w) < 2 or w in stop or prep[w] + hard[w] < 0.1 * voc[w]:
                continue
            for form, end, soft in det.get(a, ()):
                if w.endswith(end):
                    seen[context.get(p, "-"), w][form] += 1 if soft else 2
    other = {w for w in voc if voc[w] >= 5 and prep[w] + hard[w] < 0.02 * voc[w]}
    out = {}
    for k, f in seen.items():
        form, n = f.most_common(1)[0]
        # after bez, do only the genitive; after v, na no nominative of a feminine noun, and only there the locative
        fits = {"G": form in GENITIVE, "L": form not in ("jedna", "ena"), "-": form not in ("jednom", "enem")}.get(k[0], True)
        # to wielkie, not to dwa: the pronoun before a word that is no neuter
        fits = fits and (form != "jedno" or k[1].endswith(NEUTER[lang]) and not k[1].endswith("ję"))
        if k[0] and fits and n >= 0.9 * f.total() > 1:
            out[k] = form
    return voc, seen, out, other


def suffixes(w, least, most):
    return (w[-n:] for n in range(least, min(most, len(w) - 1) + 1))


def masculine(lang, voc, seen, other):
    """form of 1 of the nouns in a consonant, by their other cases"""
    m, f, one, one_f = CASES[lang]
    out = {}
    stop = set(STOP[lang].split() + " ".join(PREP[lang].values()).split())
    for w, n in voc.items():
        if w in stop or not w[0].isalpha() or len(w) < 3 or w[-1] in "aeiouyáéíóúůýěo" or n < 3 and ("-", w) not in seen:
            continue
        stems = [w] + ([w[:-2] + w[-1]] if len(w) > 3 and w[-2] == "e" and w[-3] not in "aeiouáéíóúůy" else [])
        a, b = (sum(voc[s + e] > 0 for s in stems for e in ends) for ends in (m, f))
        if ("-", w) in seen:
            x = seen["-", w].most_common(1)[0][0]
            out[w] = x if x in (one, one_f) else ""
        elif w in other or a > 1 and not b or b and not a:
            out[w] = "" if w in other else one if a else one_f
        elif lang == "sl" and voc[w + "om"] and not b:
            # vlakom: the text of sl is small, and one form in -om is enough
            out[w] = one
    return out


def masculine_endings(lang, *text):
    _, _, one, one_f = CASES[lang]
    count = collections.defaultdict(collections.Counter)
    for w, x in masculine(lang, *text).items():
        for e in suffixes(w, 2, 5):
            count[e][x] += 1
    good = [e for e, c in count.items() if c[one] >= 8 and c[one] >= 0.96 * (c[one] + c[one_f]) and c[one] >= 0.5 * c.total()]
    return {("-", "-" + e): one for e in good if not any(e[x:] in good for x in range(1, len(e)))}


def locative_endings(out):
    """vowel endings after v, na: v 1 dnevu"""
    count = collections.defaultdict(collections.Counter)
    for (c, w), form in out.items():
        if c == "L" and w[-1] in "aeiouyáéíóúůýěoąęu":
            for e in suffixes(w, 1, 4):
                count[e][form] += 1
    good = {e: c.most_common(1)[0][0] for e, c in count.items() if c.most_common(1)[0][1] >= max(20, 0.97 * c.total())}
    return {("L", "-" + e): f for e, f in good.items() if not any(e[x:] in good for x in range(1, len(e)))}


def table(lang, paths, extra):
    voc, seen, out, other = forms(lang, paths)
    text = forms(lang, extra) if extra else (voc, seen, out, other)
    if lang in CASES:
        for w, x in masculine(lang, voc, seen, other).items():
            if x == CASES[lang][2] and ("-", w) not in seen:
                out["-", w] = x
        out |= masculine_endings(lang, text[0], text[1], text[3])
    if lang == "pl":
        # zwierzę, zwierzęcia
        for w, n in voc.items():
            if n > 1 and w.endswith("ę") and voc[w + "cia"]:
                out["-", w] = out["L", w] = "jedno"
    out |= locative_endings(text[2])
    print(f"{lang}: {len(out)} rows, endings {[f'{c} {w} {f}' for (c, w), f in out.items() if w[0] == '-']}", file=sys.stderr)
    # a longer row than its ending says nothing new
    by = collections.defaultdict(list)
    for (c, w), f in sorted(out.items()):
        if w[0] == "-" or not any(out.get((c, "-" + e)) == f for e in suffixes(w, 1, 5)):
            by[c, f].append(w)
    return by


if __name__ == "__main__":
    print("# The form of 1 before a singular noun or adjective: language, context (* any; L after v, na ...; G after do, bez ...; - elsewhere), form, words and -endings.")
    print("# tools/one_forms.py: learned from the sentences of Tatoeba (https://tatoeba.org, CC BY 2.0 FR) and Common Voice (CC0). hr and bs read the rows of sr.")
    args = {l: p.split(",") for l, p in (a.split("=") for a in sys.argv[1:])}
    for lang, paths in args.items():
        if lang in DET_A:
            print(lang, "*", {"ru": "одну", "uk": "одну", "be": "адну", "pl": "jedną"}.get(lang, "jednu"), " ".join(learn(lang, paths)), sep="\t")
        if lang in ONE:
            for (c, f), ws in table(lang, paths, args.get(lang + "-endings")).items():
                print(lang, c, f, " ".join(ws), sep="\t")
