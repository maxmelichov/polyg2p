"""data/counted_case.tsv: what the words around a number say about its case (src/slavic_num.rs), learned from the sentences of Tatoeba
(CC BY 2.0 FR, https://tatoeba.org) and Common Voice (CC0).

object (ru be): verb forms with an object in the accusative right after them (купил тысячу книг). A form counts when a feminine accusative of
data/one_forms.tsv follows it (or a dative pronoun after it) at least twice and in 0.4% of its places; the forms of the past are counted together.
Forms whose subject can be the number itself, the neuter, the plural and the third person (пришло, живут тысяча человек), need 1.2%.

one (ru be pl cs sk sl sr): genitives in -a of masculine and neuter nouns (студента, bratra), before which 1 is одного, jednego: the text has
forms that only such a noun has, and not those of a feminine in -a. hr and bs read the row of sr.

A fifth of the sentences (by sha256) is not read: it is for the check.

usage: uv run tools/counted_case.py ru=rus_sentences.tsv.bz2 be=bel_sentences.tsv.bz2,cv.txt pl=... > data/counted_case.tsv
"""
import collections
import os
import sys

import one_forms

# endings of a verb: the form, and the form with another ending that the text must have too
VERBS = {
    "ru": {"safe": {"ть": "л ла ли", "ти": "ла ли", "чь": "", "у": "", "ю": "", "ешь": "ет", "ёшь": "ёт", "ишь": "ит", "ем": "ет", "ём": "ёт", "им": "ит", "ете": "ет", "ёте": "ёт", "ите": "и ит", "йте": "й", "й": "йте", "и": "ите"},
           "open": {"ет": "ут ют ешь", "ёт": "ут ют ёшь", "ит": "ят ат ишь", "ут": "ет ёт", "ют": "ет ёт", "ят": "ит", "ат": "ит"}, "past": ("л", "ла", "ло", "ли"), "i": "я"},
    "be": {"safe": {"ць": "ў ла лі", "ці": "ла лі", "чы": "", "у": "", "ю": "", "еш": "е", "эш": "э", "іш": "іць", "ем": "е", "эм": "э", "ім": "іць", "еце": "е", "йце": "й", "й": "йце", "і": "іце", "ы": "ыце"},
           "open": {"е": "уць юць еш", "э": "уць эш", "іць": "яць іш", "уць": "е э", "юць": "е", "яць": "іць", "аць": "ыць"}, "past": ("ў", "ла", "ло", "лі"), "i": "я"},
}
DATIVE = {"ru": "мне тебе ему ей нам вам им себе".split(), "be": "мне табе яму ёй нам вам ім сабе".split()}
# genitive in -a of a noun that is not feminine: endings of a masculine or neuter noun only, of a feminine one only, no ending
MASC = {
    "ru": {"а": ("ом ем ём", "ой ою"), "я": ("ем ём", "ёй ею")},
    "be": {"а": ("ом ам ем", "ой ай аю ою"), "я": ("ем ём", "яй ёй яю")},
    "pl": {"a": ("em iem owi ów", "ą ę")},
    "cs": {"a": ("em ovi ům", "ou ám ách")},
    "sk": {"a": ("om ovi ov", "ou ám ách")},
    "sl": {"a": ("om em ov ev", "o ah am ami")},
    "sr": {"a": ("ovi ima", "ama")},
}
# the genitive of the masculine determiners
DET = {
    "ru": "этого того одного моего твоего своего нашего вашего каждого", "be": "гэтага таго аднаго майго твайго свайго нашага вашага кожнага", "pl": "tego jednego mojego twojego swojego naszego waszego każdego",
    "cs": "toho jednoho mého tvého svého našeho vašeho každého", "sk": "toho jedného môjho tvojho svojho nášho vášho každého", "sl": "tega enega mojega tvojega svojega našega vašega vsakega",
    "sr": "ovog tog jednog mog tvog svog našeg vašeg svakog ovoga toga",
}
# feminine determiners in the nominative
SHE = {
    "ru": "эта та одна моя твоя наша ваша каждая", "be": "гэта тая адна мая твая наша ваша кожная", "pl": "ta jedna moja twoja nasza wasza każda", "cs": "ta jedna moje tvoje naše každá",
    "sk": "tá jedna moja tvoja naša vaša každá", "sl": "ta ena moja tvoja naša vsaka", "sr": "ova ta jedna moja tvoja naša vaša svaka",
}
# endings of verbs in -a, with another form of theirs
VERBAL = {"pl": [("ła", "łam"), ("ła", "łem"), ("a", "ać")], "ru": [("я", "ет"), ("ла", "ли")], "be": [("ла", "лі"), ("ся", "цца"), ("ся", "ся"), ("цца", "цца")]}
STOP = set("doma mnoha ona naša domova mála dla zla pada ostala wzięcia лица вчера завтра сегодня тогда когда иногда всегда туда куда никогда сюда дома учора заўтра тады калі заўсёды сюды сёння калена".split())
# есть is to be before a number, пришли to come
NO_VERB = {"есть", "пришли"}
DATA = os.path.join(os.path.dirname(__file__), "..", "data", "one_forms.tsv")


def verbs(lang, text, voc):
    fem = next(set(l.rstrip("\n").split("\t")[3].split()) for l in open(DATA, encoding="utf8") if l.startswith(lang + "\t*"))
    between = set(one_forms.DET_A[lang][0].split())
    hits, first = collections.Counter(), collections.Counter()
    for ws in text:
        for i, w in enumerate(ws):
            if w in fem:
                j = i - 1
                while j >= 0 and (ws[j] in between or ws[j] in DATIVE[lang] or ws[j].endswith(("ую", "юю"))):
                    j -= 1
                hits[ws[j] if j >= 0 else ""] += 1
            if i and ws[i - 1] == VERBS[lang]["i"]:
                first[w] += 1
    v = VERBS[lang]
    out = set()
    past = collections.defaultdict(lambda: [0, 0])
    for w in voc:
        for e in v["past"]:
            if w.endswith(e) and len(w) > len(e) + 1:
                past[w[: -len(e)]][0] += hits[w]
                past[w[: -len(e)]][1] += voc[w]
    for st, (h, n) in past.items():
        forms = [st + e for e in v["past"] if voc[st + e]]
        if h < 2 or h < 0.004 * n or len(forms) < 2 or not voc[st + v["past"][0]]:
            continue
        out.update(w for w in forms if w[len(st):] in v["past"][:2] or h >= 0.012 * n)
    for w, h in hits.items():
        if h < 2 or w in fem or w in between:
            continue
        for kind, least in (("safe", 0.004), ("open", 0.012)):
            e = max((e for e in v[kind] if w.endswith(e)), key=len, default=None)
            if e is None or h < least * voc[w] or len(w) < len(e) + 2:
                continue
            st, other = w[: -len(e)], v[kind][e].split()
            # я куплю: what stands after the pronoun
            if first[w] >= 0.1 * voc[w] if e in ("у", "ю") else not other or any(voc[st + o] for o in other):
                out.add(w)
    return out - NO_VERB


def genitives(lang, text, voc):
    he, she = set(DET[lang].split()), set(SHE[lang].split())
    m, f = collections.Counter(), collections.Counter()
    for ws in text:
        for a, b in zip(ws, ws[1:]):
            m[b] += a in he
            f[b] += a in she
    out = set()
    for w, n in voc.items():
        end = next((e for e in MASC[lang] if w.endswith(e)), None)
        # (время, имя: nominatives; be калена, прадпрыемства too, which have no form in a consonant or hardly any)
        if end is None or len(w) < 3 or n < 2 or not w.isalpha() or w in STOP or w.endswith("мя"):
            continue
        st = w[: -len(end)]
        # zauważyła (zauważyłam), układa (układać), работая (работает), напала (напалі)
        if any(w.endswith(e) and voc[w[: -len(e)] + x] for e, x in VERBAL.get(lang, [])):
            continue
        a, b = (sum(voc[st + e] for e in x.split()) for x in MASC[lang][end])
        kinds = sum(voc[st + e] > 0 for e in MASC[lang][end][0].split())
        bare = voc[st] + voc[st + "ь"] + voc[st + "й"] + voc[st + "о"] + voc[st + "o"]
        if lang == "be" and (w.endswith("ства") or not voc[st] + voc[st + "ь"] + voc[st + "й"] + voc[st + "к"]):
            continue
        # after one of the determiners, or by its other forms alone (дома, глаза are plurals too, but not after 1)
        if f[w] == 0 and (m[w] > 4 or m[w] and (a and a > 10 * b and bare or m[w] >= 3 and not b) or not b and bare and (a > 1 or kinds > 1)):
            out.add(w)
    return out


if __name__ == "__main__":
    print("# What the words around a number say about its case: language, object (verb forms before an accusative) or one (genitives in -a of masculine and neuter nouns), words.")
    print("# tools/counted_case.py: learned from the sentences of Tatoeba (https://tatoeba.org, CC BY 2.0 FR) and Common Voice (CC0). hr and bs read the row of sr.")
    for lang, paths in (a.split("=") for a in sys.argv[1:]):
        text = list(one_forms.words(paths.split(","), lang, r"[^\W\d_]+|[^\w\s]"))
        voc = collections.Counter(w for ws in text for w in ws)
        rows = ([("object", verbs(lang, text, voc))] if lang in VERBS else []) + [("one", genitives(lang, text, voc))]
        for name, ws in rows:
            print(f"{lang} {name}: {len(ws)}", file=sys.stderr)
            print(lang, name, " ".join(sorted(ws)), sep="\t")
