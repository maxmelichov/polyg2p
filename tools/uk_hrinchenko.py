"""data/uk_hrinchenko.tsv: Ukrainian stress from Borys Hrinchenko, Словарь української мови (Kyiv 1907-1909, reprint Berlin 1924).

usage: uk_hrinchenko.py fetch pages.jsonl      the proofread pages of Ukrainian Wikisource
       uk_hrinchenko.py build pages.jsonl all.tsv [text.txt]      every form, 670,000 of them
       uk_hrinchenko.py forms all.tsv > data/uk_hrinchenko_forms.tsv      all forms but MODERN, by stem (run by tools/count_tables.py)
       uk_hrinchenko.py rows all.tsv g2p text... > data/uk_hrinchenko.tsv      with that table empty in g2p; text: plain sentences

The dictionary is in the public domain: published before 1931, its editor died in 1910 (the licence tag of
https://uk.wikisource.org/wiki/Словарь_української_мови_(1924)). Taken from an entry: the headword with its accent, the
grammatical label and the accented endings printed after the headword (вода́, ди́; каза́ти, кажу́, жеш); no definitions, no
examples. The other forms are inflected here, and only where the accent follows from what is printed: a plural that may move the
accent (жі́нка, жінки́) is left out. A form that gets two accents is left out too.

`forms` writes them all; only the words of MODERN are left out. Nothing else decides about a row: no other dictionary is looked at.
`rows` is older and keeps the forms that occur in modern text (Tatoeba, Common Voice) and for which the ending statistics (uk_stem.tsv,
uk_suffix.tsv: counts over Wiktionary) give another stress. A row is therefore a contradiction between 1907-1909 and those
statistics, and either may be wrong. Left out:
- words of the lists CLOSED and COMMON of src/uk.rs, which are read first;
- MODERN: words whose stress has moved since 1909, or whose frequent reading is another word (морю of море, not of морити). It cites
  no source: it is the judgement of those who read the rows, by their knowledge of today's language. The rows among the 6,000 most
  frequent words were read one by one, and about a third of the others.
54 rows of data/uk_hrinchenko.tsv are added by hand to the output: words accented elsewhere in the dictionary's text (село́, зако́ну).

Wikisource has not yet proofread the pages from мертвець to the end of Н. text.txt is `pdftotext -layout` of the free text copy of
the 1907-1909 edition, https://r2u.org.ua/main/dicts ("Поширюється безкоштовно. Виготовлення додаткових копій вітається."); its
accented headwords are read where Wikisource lacks the word or its accent (2,466 of them; the two agree on 98.9 % of 18,000 common words).
"""
import collections, json, os, re, sys, time, urllib.parse, urllib.request

A = "́"
V = "аеєиіїоуюя"
TITLE = "Грінченко. Словарь української мови (1924). Том {}.djvu/"


def fetch(out):
    def get(**k):
        k.update(format="json", formatversion="2")
        url = "https://uk.wikisource.org/w/api.php?" + urllib.parse.urlencode(k)
        for t in range(8):
            try:
                return json.load(urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "polyg2p-tools/1.0"}), timeout=60))
            except OSError as e:
                print(e, file=sys.stderr)
                time.sleep(10 * (t + 1))
        sys.exit("gave up")

    with open(out, "w", encoding="utf8") as f:
        for vol in (1, 2):
            c = {}
            while True:
                d = get(action="query", generator="allpages", gapnamespace="250", gapprefix=TITLE.format(vol), gaplimit="50", prop="revisions", rvprop="content", rvslots="main", **c)
                for p in d.get("query", {}).get("pages", []):
                    if "revisions" in p:
                        f.write(json.dumps({"t": p["title"], "x": p["revisions"][0]["slots"]["main"]["content"]}, ensure_ascii=False) + "\n")
                if "continue" not in d:
                    break
                c = d["continue"]
                time.sleep(3)


def nv(w):
    return sum(c in V for c in w)


def plain(w):
    return w.replace(A, "")


def mark(w):
    """vowel index of the accent; None without one, -1 with two (both are allowed: the entry does not decide)"""
    k = [sum(c in V for c in w[:i]) - 1 for i, c in enumerate(w) if c == A]
    return None if not k else k[0] if len(set(k)) == 1 else -1


def join(base, piece):
    """вода + ди = води: the printed ending replaces the word from the last place where its first letter stands"""
    if piece == base:
        return base
    first = piece[0]
    for i in range(len(base) - 1, 0, -1):
        if base[i] == first:
            return base[:i] + piece
    # казати, жу; бефель, єш: the ending starts with a letter the word lacks
    return None


def entries(pages):
    """(label, [bold group as a list of printed words])"""
    for l in open(pages, encoding="utf8"):
        x = json.loads(l)["x"]
        x = re.sub(r"<noinclude>.*?</noinclude>", "", x, flags=re.S)
        x = re.sub(r"<[^>]*>|\{\{[^{}]*\}\}", "", x)
        x = re.sub(r"\[\[(?:[^|\]]*\|)?([^\]]*)\]\]", r"\1", x).replace("’", "'")
        for para in x.split("\n"):
            if not para.startswith("'''"):
                continue
            m = re.search(r"''\s*((?:ж|м|с|гл|нар|мн|об|числ|чис|пред|м[ѣі]ст|сз|меж|прил)\b[^']*)''", para[:260])
            head = para[: m.start()] if m else para[:120]
            groups = [g for g in re.findall(r"'''(.+?)'''", head)]
            if not groups:
                continue
            yield (m[1].strip() if m else ""), [[p.strip().lower() for p in re.sub(r"^[IVX]+\.\s*", "", g).strip(" .,;:!?").split(",")] for g in groups]


def text_copy(path, known):
    """entries of the text copy whose headword is not in `known`, the headwords that have their accent already"""
    x = open(path, encoding="utf8").read().replace("’", "'")
    w = "[а-яіїєґ'" + A + "]+"
    for l in re.sub(r"\n (?=\S)", " ", x).split("\n"):
        m = re.match("([А-ЯІЇЄҐ]" + w + "(?:, -?" + w + r"){0,3})[,.]? *(?:(?:сов|несов)\. в\.[^.]{0,60}?, )?(м|ж|с|гл|нар|мн)?\b", l)
        if m and A in m[1]:
            g = [p.strip(" -.").lower() for p in m[1].split(",")]
            label = m[2] or ""
            if len(g) > 1 and g[-1] in ("м", "ж", "с", "гл", "нар", "мн"):  # Мішо́к, -шка́, м.
                label = g.pop()
            if plain(g[0]) not in known:
                yield label, [g]


HARD = ("ий ого ому им ім а ої ій у ою е і их ими", 1)
SOFT = ("ій ього ьому ім я ьої ю ьою є і іх іми", 1)
MONO_PAST = re.compile("(бра|да|жи|пи|бу|зва|спа|рва|гна|жда|взя|ня|ли|кля|ви|пря|тя|мер|пли|гни|лля|ї|дра|тка|йня|спі|цві)ти(ся)?$")


class Forms:
    def __init__(self):
        self.f = collections.defaultdict(lambda: collections.defaultdict(set))

    def add(self, w, k, rank):
        """rank 0: printed, 1: inflected"""
        if k is not None and 0 <= k < nv(w) and nv(w) > 1 and re.fullmatch("[а-щьюяґєії']+", w):
            self.f[w][rank].add(nv(w) - 1 - k)


def adjective(o, w, k):
    for end, tab in (("ий", HARD), ("ій", SOFT)):
        if w.endswith(end):
            st = w[:-2]
            for e in tab[0].split():
                o.add(st + e, k, int(e != end))  # the first vowel of the ending carries an end accent


def noun(o, w, k, gen, gk, label):
    n = nv(w)
    add = lambda st, ends, kk: [o.add(st + e, kk, 1) for e in ends.split()]
    at_end = lambda st: nv(st)  # first vowel after the stem
    if "ж" in label or w[-1] in "ая":
        if w.endswith("а") or w.endswith("я"):
            st, soft = w[:-1], w[-1] == "я"
            stem_accent = k < n - 1
            if soft and st[-1] in V + "'ь":  # надія: ії, ію, ією, ій
                ends = "ї ю єю"
            elif soft:
                ends = "і ю ею"
            elif st[-1] in "жчшщ":
                ends = "і у ею"
            else:
                ends = "и у ою"
            dat = {"к": "ц", "г": "з", "х": "с", "ґ": "з"}.get(st[-1])
            if stem_accent:
                add(st, ends, k)
                if dat:
                    o.add(st[:-1] + dat + "і", k, 1)
                elif not soft and st[-1] not in "жчшщ":
                    o.add(st + "і", k, 1)
                if not st.endswith("к") and n > 2:
                    add(st, "ям ями ях" if soft else "ам ами ах", k)
            else:
                add(st, " ".join(e for e in ends.split() if e not in "ую"), at_end(st))
                if dat:
                    o.add(st[:-1] + dat + "і", at_end(st), 1)
                elif not soft and st[-1] not in "жчшщ":
                    o.add(st + "і", at_end(st), 1)
        elif w.endswith("ість") and k < n - 1:
            add(w[:-4], "ості істю остей остям остями остях", k)
        elif w[-1] == "ь" and k < n - 1 or w[-1] in "жчшщ":
            o.add((w[:-1] if w[-1] == "ь" else w) + "і", k, 1)
    elif "с" in label:
        if w.endswith(("ння", "ття", "лля", "ззя", "сся", "ддя", "ччя", "жжя", "ццю", "шшя")):
            add(w[:-1], "ю ям і", k)
        elif w[-1] in "оея" and not w.endswith("ля") or w[-1] == "о":
            st = w[:-1]
            if k < n - 1:
                add(st, "а у ом і" if w[-1] == "о" else "я ю ям і", k)
                if n > 2 and w[-1] == "о":
                    add(st, "ам ами ах", k)
            elif w[-1] == "о":
                add(st, "а у ом і", at_end(st))
    elif "м" in label and gen:
        st, e = gen[:-1], gen[-1]
        if e not in "аяую":
            return
        soft = e in "яю"
        if gk is not None and gk == nv(gen) - 1:  # кінь, коня: the accent stays on the ending
            add(st, "я ю ем еві і ів ям ями ях" if soft else "а у ом ові и і ів ам ами ах", at_end(st))
        elif k < nv(st):
            add(st, "я ю ем еві і єм єві" if soft else "а у ом ові і ем еві", k)
            if nv(st) > 2 or w.endswith("ець"):
                add(st, "і ї ів їв ям ями ях" if soft else "и ів ам ами ах", k)


def verb(o, w, k, one, k1, two, k2):
    refl = w.endswith("ся")
    b = w[:-2] if refl else w
    if not b.endswith("ти") or len(b) < 4:
        return

    def add(f, kk, rank=1):
        if refl:
            o.add(f + "ся", kk, rank)
            if f[-1] in V:
                o.add(f + "сь", kk, rank)
        else:
            o.add(f, kk, rank)

    add(b, k, 0)
    st = b[:-2]
    if st[-1] in V and k == nv(st) - 1 or st[-1] in V and k < nv(st) - 1:
        if not MONO_PAST.search(b) or k < nv(st) - 1:
            for e in ("в", "ла", "ло", "ли", "вши"):
                add(st + e, k)
    elif k == nv(b) - 1 and st[-1] not in V:  # нести́: несла́
        for e in ("ла", "ло", "ли"):
            add(st + e, nv(st))
    cut = lambda f: f[:-2] if f.endswith("ся") else f
    if not one or not two:
        return
    one, two = cut(one), cut(two)
    if one[-1] not in "ую" or not re.search("[еєиї]ш$", two) or k1 is None or k2 is None:
        return
    add(one, k1, 0)
    add(two, k2, 0)
    base, th = two[:-2], two[-2]
    end = k2 == nv(two) - 1
    last = lambda f: nv(f) - 1 if end else k2
    if th in "еє":
        forms = [base + th, base + th + "мо", base + th + "те", one + "ть"]
    else:
        soft = base[-1] in "бпвмф"
        pl = base + ("ять" if th == "ї" or base[-1] not in "жчшщ" else "ать")
        forms = [base + th + "ть", base + th + "мо", base + th + "те", base + "лять" if soft else pl]
    for f in forms:
        add(f, last(f))
    if not end:
        add(forms[3][:-2] + "чи", k2)
    if one[-1] == "ю" and one[-2] in V and th == "є" and not end:
        add(one[:-1] + "й", k2)
        add(one[:-1] + "йте", k2)
    elif k1 == nv(one) - 1 and base[-1] not in V:
        add(base + "и", nv(base))
        add(base + "іть", nv(base))


def printed(word, k, piece, prev=None):
    """(form, accent) of an ending printed after the word; prev: the form before it, (form, accent)"""
    p = plain(piece)
    if not p or not re.fullmatch("[а-щьюяґєії']+", p):
        return None, None
    f = None
    for b in ([prev[0]] if prev and prev[0] else []) + [word]:
        f = join(b, p)
        if f is None and re.fullmatch("[єеиї]ш(ся)?", p):  # бехаю, єш
            r = re.sub("(ю|у)(ся)?$", "", b)
            f = r + p if r != b else None
        if f:
            break
    if not f:
        return None, None
    kept = nv(f) - nv(p)  # vowels before the printed piece
    m = mark(piece)
    if m == -1:
        return f, None
    if m is not None:
        return f, kept + m
    # no accent on the piece: it is on a vowel before it
    for kk in ([prev[1]] if prev and prev[1] is not None else []) + [k]:
        if kk < kept:
            return f, kk
    return f, kept - 1 if kept else None


def build(pages, out, text=None):
    o = Forms()
    n = collections.Counter()
    all_entries = list(entries(pages))
    if text:
        all_entries += list(text_copy(text, {plain(g[0]) for _, groups in all_entries for g in groups if mark(g[0]) is not None or nv(g[0]) < 2}))
    for label, groups in all_entries:
        for g in groups:
            w, k = plain(g[0]), mark(g[0])
            if not re.fullmatch("[а-щьюяґєії']+", w):
                n["not a word"] += 1
                continue
            if k is None and nv(w) == 1:
                k = 0
            if k is None or k == -1:
                n["no single accent"] += 1
                continue
            n["used"] += 1
            verbal = re.search("ти(ся)?$", w) and (label.startswith("гл") or not label)
            if not verbal:
                o.add(w, k, 0)
            if len(g) >= 3 and w.endswith(("ий", "ій")) and plain(g[1]) in ("а", "я"):
                adjective(o, w, nv(w) - 1 if k == nv(w) - 1 else k)
            elif verbal:
                one = printed(w, k, g[1]) if len(g) > 1 else (None, None)
                two = printed(w, k, g[2], one) if len(g) > 2 else (None, None)
                verb(o, w, k, *one, *two)
            elif label[:1] in ("ж", "м", "с") and not label.startswith(("мѣ", "мі", "мн", "меж", "сз")) and "мн" not in label:
                gen = printed(w, k, g[1]) if len(g) > 1 else (None, None)
                if gen[0]:
                    o.add(gen[0], gen[1], 0)
                noun(o, w, k, *gen, label)
    two = 0
    with open(out, "w", encoding="utf8") as f:
        for w, r in sorted(o.f.items()):
            s = r.get(0) or r.get(1)
            if len(s) == 1:
                f.write(f"{w}\t{next(iter(s))}\t{int(not r.get(0))}\n")  # 0: printed, 1: inflected
            else:
                two += 1
    print(dict(n), len(o.f) - two, "forms,", two, "with two accents left out")


# start of a form (or all of it, with $) whose stress today is not the printed one, or whose frequent reading is another word
MODERN = re.compile("(" + "|".join("""
сподів коні$ поча(ла|ло|ли)(ся|сь)?$ сльози$ душу$ стіни$ отрима утрима втрима затрима дотрима стрима$ стрима[влйтєю] спокою$ поза$ зорі$ різн[іуи] брови$ самим самих спали$
правил страху$ яйця$ хвор[аі]$ гаряч плачу$ темні$ чутно п'ян держав коліс$ колеса пропали$ горд рідні$ порожн користу збори$ щоки$ вівці$ стел[юі]$ бджоли$ різдва$ публі
деревам деревах гнів птах[ао] простір$ стріли$ гетьман зросту$ жнива$ півдн південь$ сходи$ коси$ закони$ чобіт$ холодно[їю]$ поли$ твори$ стражд швидкіст турбу ролі$ струни$ луки$ попали$ держал знаки$
приклади$ терп[ил] держить$ держиш$ держиться$ батьківщи п'ят[ау]$ сума$ суми$ сумою$ перекладач смердить$ судна$ царськ сосни$ океан вагонів$ кози$ лози$ поводи$ бабів$ беріг$ віжки$ повік$ ступінь$
лів[аеиіоу] привітн віддали$ ковбаси$ ладен$ значиться$ сторожу$ поважа вал(ів|ах)$ пошкоду знаком$ поклони$ страхом$ орган[иіао] шкільн середу$ ледач запаси$ залиш[ие] лиши[тш] лишимо закінч[иа][тмш] скінч[иа][тмш] грізн вовком
покій$ ребра$ прощу$ слідує$ слідуй вигідн клопоти$ груді$ куми$ вищу$ сільськ правилам танки$ верстви$ інтерес титул катя$ волі[юєї] виклада присяг діри$ слідуємо годи$ труби$ попадеш$ пали$ картоплян обдав облав
постелю$ свіжу$ бажан дружки$ футів$ чесну$ дохід$ підступн пляшк[иа]$ подушк[иа]$ шматки$ листки$ купці$ ватажки$ робітник рубк[иу]$ шашки$ поправку$ записк зарядк перерву$ застав$ зайшла$ дійшла$ понесла$ молитв завод[іу]
вінчанн відпочине розмір переговори$ шпитал вражен вояка$ вояки$ бразилі заразом$ розлученн дорученн визволенн вивченн вибаченн пробаченн лікар[іяо] словник рушник кладовищ відома$
появи$ каменів$ задн ладом$ опали$ доноси$ хмарн катів$ люб'язн голосу заразн відпочива посилк переліт$ ясній$ давню$ оно$ вазі$ доступн закупи$ пошк життєв досліди$ пітьма$ зача тони$ виготовля полом$ ставки$ смішн
кільця$ закладу$ заклади$ стегна$ свічі$ оглух$ дотеп припаси$ зв'язк осі$ сергі виписують$ прикраси[тв] диханн жовтки$ остигає$ меншу$ обрізан вовкові$ чергов голій$ подовжи смажен вечірках$ вечірками$ переїзд ядра$ закінчать$ чайн
скури$ ваби[лтв] піддан ухвали$ губі$ одинака$ треби$ русина$ валю$ трудово чуйн спори$ танку$ семен дієв закінчите$ козач вишиванк іванк манія$ шахтар даша$ варвар каштано спекота$ лікарськ божествен видим духово зона$ якове$ запливають$
мешканн військов орду$ жону$ виконан чорнот стаємо$ нечутно бригад богів$ боків$ ідемо$ видається$
судьби$ кубані$ тарани$ учителям[и]?$ ксьондз руди$ поїдем$ спорити$ пристави$
атаманами$ бабцю$ блохи$ бороди$ борсук$ бігом$ вагітна$ велик$ весняний$ вечірка$ вечірку$ висок$ вияснення$ воякам$ відав$
відділи$ відповіддю$ галю$ гербом$ гербі$ голубів$ горбом$ гостя$ готів$ далека$ дарем$ дерев'яна$ дерев'яний$ дерев'яну$
дерев'яні$ деяк$ докори$ докором$ дурманом$ дурнів$ жидів$ задоволення$ задоволенням$ займанщиною$ закона$ законові$ закруті$
зачіпку$ звали$ зеленіють$ зеленіє$ злочин$ знака$ знаками$ знаків$ католики$ католиком$ княжу$ копій$ кохана$ крила$ кручу$
кулям$ ласкав$ лисок$ ложу$ манією$ морю$ нагоди$ обов'язками$ обов'язком$ обідню$ оглядачі$ оновлення$ оповісти$ опори$ оселю$
отамани$ павуком$ павуку$ падає$ перевесла$ переселення$ перестань$ пестити$ поворотної$ погані$ поглядів$ подала$ подали$
подушкою$ подушці$ пожадливістю$ поздоровлення$ поліг$ помилка$ помилки$ помилку$ помилці$ поріж$ посвята$ потягами$ похвалу$
приведення$ припали$ присох$ присязі$ пришле$ прорив$ проявах$ пряжених$ піхотою$ робітниця$ рушення$ самозречення$ синові$
смачна$ стиснув$ стиснула$ столові$ сурмачі$ танками$ товаришу$ точках$ тумана$ тумані$ туманів$ упирі$ урядом$ уряді$ утікачі$
фуражу$ хибну$ хорошу$ цісі$ шепотів$ шипів$ іменам$ іменами$
багачем$ бездіяльним$ буднів$ валками$ верхів'я$ верхів'ї$ вершник$ вершника$ вершникові$ вершником$ вечірок$ виганяв$ виганяла$ виганяли$ вигинаючи$
вигинаючись$ вигодами$ виписує$ ворожбитами$ ворожбити$ ворожбитів$ вороняче$ вугілля$ вугіллям$ вугіллі$ вудок$ віддихи$ віддиху$ відкидала$ відльоту$
відпочинуть$ відпущення$ відчаєм$ вітрянка$ вітрянки$ вітрянкою$ вітрянку$ галява$ галяву$ галяві$ гаяння$ глеки$ гострять$ грайливий$ грайливі$
грудками$ грудках$ гіллячками$ держите$ доглядач$ договорів$ доносився$ доносилося$ дорожня$ дорожні$ дотики$ дотику$ душні$ діяльний$ жалобу$ жерла$
забавні$ завершимо$ завойовника$ завойовників$ завчасу$ загусла$ замітка$ замітки$ запалення$ заснуть$ затвердив$ затвердила$ затвердити$ зважаться$
звузилася$ звузилися$ злодійства$ злодійство$ злодійством$ злодійського$ злодійському$ злочином$ зменшив$ зменшила$ зменшили$ знизив$ знизила$ знизило$
знизити$ зірвуться$ каштани$ каштанів$ квадратове$ кишкового$ кишкову$ ключові$ копито$ котора$ котори$ которі$ кулешу$ кумівстві$ купилися$ кільцями$
кільцях$ лисій$ мармурові$ межиріччі$ належите$ непривітна$ непривітне$ непривітний$ непривітні$ обшивки$ обшивку$ овеча$ одинаки$ одинаком$ озимину$
опускаю$ опускаючи$ опускає$ опускаєш$ опікуном$ очищення$ пам'ятний$ пам'ятного$ перевершив$ перевершила$ перевершило$ пересуваючи$ пестила$
пестились$ пестило$ платна$ платних$ побутові$ повеселимося$ повістку$ подвоїтися$ покупка$ покупки$ покупкою$ покупку$ покінчимо$ полячка$ помилкою$
поміркована$ помірковані$ понизили$ попередивши$ попередила$ попередили$ попередить$ попередня$ посадові$ послабив$ послугами$ послугою$ поспішна$
поспішних$ потепліло$ потепліє$ похоронним$ прикидав$ прикидала$ прикидали$ прикрасила$ примусові$ примхливий$ примхливої$ примітив$ примітила$
примітили$ пристрою$ пристроєм$ пристрій$ проб'ємося$ проклятущу$ пустотлива$ пустотливою$ пустотливі$ пушку$ підлого$ ранкові$ рогатиною$ рогатину$
розбагатів$ розбагатіли$ розбагатіти$ розбивають$ розбиваючи$ розбиває$ розбиваємо$ розбиваєш$ розвинув$ розвинулася$ розвинути$ розвинутися$ річище$
садівника$ садівниками$ садівники$ серцевого$ сизій$ скидався$ скидала$ скидалася$ скидали$ скидались$ скидалось$ скидалося$ скликаючи$ скрутних$
скрутному$ скрутній$ скупилася$ слідував$ слідували$ слідувало$ слідувати$ слідують$ снідання$ спокоєм$ спорить$ спішна$ статуями$ ствердив$ ствердили$
стисни$ стиснувши$ стиснули$ стиснуло$ стиснути$ столову$ сторожами$ стоянки$ стоянок$ стоянці$ стрункою$ таборових$ танкам$ танком$ танків$ тараном$
толока$ толоку$ травневі$ трачу$ трудове$ трудовий$ трудові$ туманами$ тумани$ туманом$ тісниться$ хлопчаком$ черв'яка$ чорнява$ чутний$ чутним$ чутні$
шерстяний$ шкодував$ шкодувала$ шкодували$ шкодувати$ школярем$
""".split()) + ")")


def rows(tsv, g2p, *texts):
    import subprocess

    count = collections.Counter()
    for p in texts:
        for l in open(p, encoding="utf8"):
            count.update(re.findall("[а-щьюяґєії']+", re.sub("[’ʼ]", "'", l.rstrip("\n").split("\t")[-1].lower())))
    lex = {w: int(k) for w, k, _ in (l.rstrip("\n").split("\t") for l in open(tsv, encoding="utf8"))}
    data = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    src = open(data + "/src/uk.rs", encoding="utf8").read()
    listed = set(re.findall(r'\("([^"]+)", \d+\)', src[src.index("const CLOSED") : src.index("fn stress_from_end")]))
    words = sorted(w for w in count if w in lex and w not in listed and not MODERN.match(w))
    out = subprocess.run([g2p, "uk"], input="\n".join(words) + "\n", capture_output=True, text=True).stdout.split("\n")
    print("# Ukrainian word stress from Borys Hrinchenko, Словарь української мови (Kyiv 1907-1909; reprint Berlin 1924), public domain, as transcribed on Ukrainian Wikisource: printed accents of the headwords and their endings, other forms inflected from them by tools/uk_hrinchenko.py. Only forms that occur in Tatoeba / Common Voice sentences and that the ending statistics (counts over Wiktionary) stress otherwise. Words known to have moved since 1909 are left out, but not every row has been read: some still give the stress of 1909. word<TAB>stress (vowel index from the end, 0 = last).")
    for w, ipa in zip(words, out):
        ipa = ipa.replace("iː", "i")
        k = ipa.find("ˈ")
        if k >= 0 and len(re.findall("[aouɛɪi]", ipa[k:])) - 1 != lex[w]:
            print(f"{w}\t{lex[w]}")


# what `forms` may cut off a word, besides -ся and -сь; any list will do, this one makes a small file
ENDINGS = """а я о е є у ю и і ї ь й ом ем єм ою ею єю ові еві єві ам ям ами ями ах ях ів їв ей ий ій ого ому його йому ього ьому им ім їм их іх їх ими іми їми ої ьої ьою
ти в ла ло ли вши ш мо те єш єте ємо ть ють еш ете емо уть иш ите имо ить ять ать їш їте їмо їть чи ючи учи ачи ячи йте іть імо""".split()


def forms(tsv):
    from test_words import uncounted

    k = {}
    for l in open(tsv, encoding="utf8"):
        w, st = l.rstrip("\n").split("\t")[:2]
        if not MODERN.match(w) and not uncounted(w):
            k[w] = nv(w) - 1 - int(st)
    ends = [e + r for e in [""] + ENDINGS for r in ("", "ся", "сь")]
    cuts = lambda w: [w[: len(w) - len(e)] for e in ends if w.endswith(e) and len(w) - len(e) > 1]
    n = collections.Counter((s, st) for w, st in k.items() for s in cuts(w))
    of = collections.defaultdict(list)
    for w, st in k.items():
        s = max(cuts(w), key=lambda s: (n[s, st], len(s)))
        of[s, st].append(w[len(s) :] or "-")
    sets = {x: i for i, (x, _) in enumerate(collections.Counter(tuple(sorted(v)) for v in of.values()).most_common())}
    print("# Every Ukrainian form with its stress from Borys Hrinchenko, Словарь української мови (Kyiv 1907-1909; reprint Berlin 1924), public domain: printed accents of the headwords and their endings, the other forms inflected from them by tools/uk_hrinchenko.py. No other source. Words whose stress has moved since 1909 are left out as far as they were noticed. First the sets of endings (- is none), an empty line, then stem<TAB>stressed vowel counted from the start of the word (0 = first)<TAB>number of the set, sorted.")
    for x in sets:
        print(*x)
    print()
    for (s, st), v in sorted(of.items()):
        print(s, st, sets[tuple(sorted(v))], sep="\t")


if __name__ == "__main__":
    {"fetch": fetch, "build": build, "rows": rows, "forms": forms}[sys.argv[1]](*sys.argv[2:])
