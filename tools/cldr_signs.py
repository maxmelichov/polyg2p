# /// script
# requires-python = ">=3.9"
# ///
"""Writes data/signs/CODE.tsv for the languages of data/rules: the words for signs, units, dates and large numbers that the Unicode CLDR has.

uv run tools/cldr_signs.py CLDR_CHECKOUT [CODE...]   (a sparse checkout with common/main, common/annotations and common/dtd)

Source: Unicode CLDR (Unicode License v3). common/main: units (long), currencies, compact decimal formats, number symbols, list
patterns, the Gregorian calendar. common/annotations: names and keywords of the signs. A value that is inherited (three arrows) or a
draft nobody confirmed is not taken. An annotation is a name ("plus sign"), so SAID says which of its words are spoken in a sum;
every one of them must stand in the annotation of that sign, or the script stops. `~` marks the name of the operation
(multiplication), which is understood but may not be the usual way to say the sum.
A word that the rule file has already wins; the note then gives the one of CLDR. A row is the script's own only if its source names
nothing but the files the script reads (OWN). Every other row stays as it is, and so do the comments of a table: rows from another
source, and rows of these files that were put right, whose source begins with "corrected: reason".
"""
import collections
import glob
import os
import re
import sys
import unicodedata
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# CLDR files whose code is not that of the rule file
FILE = {"crk": "csw", "glv": "gv", "cor": "kw", "lub": "lu", "nde": "nd", "pli": "pi", "run": "rn", "snd": "sd", "aii": "syr", "shi": "shi_Latn", "mni": "mni_Mtei", "kxv": "kxv_Orya"}
# CLDR writes these in another script than the rule file
SCRIPT = {"hnj", "kaa", "lzz", "tzm"}
# their tables are written by hand
HAND = {"fa", "gl", "is", "nn", "oc", "ur"}
# rows with a letter that the rule file does not read (tested with `g2p rules-trace`)
UNREAD = {
    "bgn": "amp", "cad": "months", "dje": "months", "dyo": "months", "kea": "million_abbr", "lrc": "months", "mas": "months", "seh": "usd gbp", "sg": "months", "wae": "months weekdays",
}
SIGN = {
    "pm": "±", "ge": "≥", "le": "≤", "gt": ">", "lt": "<", "ne": "≠", "approx": "≈", "times": "×✖", "div": "÷➗", "eq": "=", "plus": "+➕",
    "minus": "−➖", "hash": "#", "at": "@", "slash": "/", "underscore": "_", "dot": ".",
}
SAID = {
    "ak": "pm=nkabom-tefirimu;ge=so sene anaa yɛ;le=sua sene anaa yɛ;gt=so sene;lt=sua sene;times=mpɛn;div=~kyɛ mu;eq=yɛ;plus=ka bom;hash=nɔma;slash=selahye;dot=dɔɔto",
    "as": "pm=যোগ-বিয়োগ;ge=ইয়াতকৈ ডাঙৰ বা সমান;le=ইয়াতকৈ সৰু বা সমান;gt=ইয়াতকৈ ডাঙৰ;lt=ইয়াতকৈ সৰু;ne=সমান নহয়;approx=প্ৰায় সমান;times=গুণ;div=হৰণ;eq=সমান;plus=যোগ;minus=বিয়োগ;hash=নম্বৰ;at=এট;slash=শ্লেছ;underscore=নিম্ন ৰেখা;dot=বিন্দু",
    "ba": "pm=плюс-минус;ge=ҙурыраҡ йәки тигеҙ;le=бәләкәйерәк йәки тигеҙ;gt=күберәк;lt=әҙерәк;ne=тигеҙ түгел;approx=тигеҙ тиерлек;times=~ҡабатлау;div=~бүлеү;eq=тигеҙ;plus=плюс;minus=минус;hash=номер;at=эт;slash=ҡыя һыҙыҡ;underscore=аҫҡы һыҙыҡ;dot=нөктә",
    "blo": "times=~akpalá;div=~ʊyʊgʊ;eq=ɩ lee;plus=ʊpelu;dot=ʊyiɖu",
    "br": "times=~liesaat;div=~rannañ;plus=mui;minus=nemet;at=krogenn;slash=beskell;underscore=barrennig-izel;dot=pik",
    "chr": "pm=ᎦᏟᏐᏗᏱ-ᎠᏣᎴᏍᏗᏱ;ge=ᏭᏔᏅ ᎠᎴᏱᎩ ᎢᏧᎳᎭ;le=ᏩᎦᏲᏢ ᎠᎴᏱᎩ ᎢᏧᎳᎭ;gt=ᏭᏔᏅ;lt=ᏩᎦᏲᏢ;ne=Ꮭ ᎢᏧᎳ ᏱᎩ;approx=ᎢᏧᎳᏢ;times=ᎢᏳᏩᎪᏗ;div=~ᎢᎦᏛ;eq=ᎢᏧᎳᎭ;plus=ᎦᏟᏐᏗᏱ;underscore=ᎡᎳᏗ ᎠᏍᏓᏅᏅᎢ",
    "cv": "pm=плюс-минус;ne=танлăх мар;times=~хутлани;div=~пайлану;eq=танлăх;plus=плюс;minus=минус;hash=номер;at=йытă;slash=слэш;underscore=аялтан туртни;dot=пӑнчӑ",
    "cy": "pm=plws-minws;ge=mwy na neu’n gyfartal;le=llai na neu’n gyfartal;gt=mwy na;lt=llai na;ne=ddim yn gyfartal;approx=bron yn gyfartal;times=~lluosi;div=~rhannu;eq=cyfartal i;plus=plws;minus=minws;hash=rhif;at=at;slash=slaes;underscore=llinell isel;dot=dot",
    "dsb": "pm=plus a minus;ge=wětše ako abo jadnak wjelike;le=mjeńše ako abo jadnak wjelike;gt=wětše ako;lt=mjeńše ako;approx=pśibližnje;times=razow;div=pśez;eq=rowno;plus=plus;minus=minus;at=et;slash=nakósna smužka;underscore=dolna smužka;dot=dypk",
    "eu": "pm=plus-minus;ge=hau baino handiagoa edo berdina;le=hau baino txikiagoa edo berdina;gt=hau baino handiagoa;lt=hau baino txikiagoa;ne=ez da berdin;approx=ia berdin;times=~biderkatu;div=~zatitu;eq=berdin;plus=plus;minus=minus;at=a bildua;slash=barra;underscore=azpimarra;dot=puntua",
    "fa": "pm=به‌اضافه-منها;ge=بزرگتر یا مساوی;le=کوچکتر یا مساوی;gt=بزرگتر از;lt=کوچکتر از;ne=نامساوی;approx=تقریباً مساوی;times=ضرب;div=تقسیم;eq=مساوی;plus=به‌علاوه;minus=منها;hash=شماره;at=اَت;underscore=زیرخط;dot=نقطه",
    "fo": "pm=pluss-minus;ge=størri enn ella javnt;le=minni enn ella javnt;gt=størri enn;lt=minni enn;times=ganga;div=~býta;eq=javnlíkt;plus=pluss;minus=minus;at=kurla;slash=skákstrika;underscore=undirstriking;dot=punktum",
    "ga": "pm=móide-lúide;ge=níos mó ná nó cothrom le;le=níos lú ná nó cothrom le;gt=níos mó ná;lt=níos lú ná;approx=beagnach cothrom le;times=~iolrú;div=~roinnt;eq=cothrom le;plus=móide;minus=lúide;hash=uimhir;slash=slais;underscore=folíne;dot=ponc",
    "gd": "pm=plus-minus;ge=nas motha no co-ionnann;le=nas lugha no co-ionnann;gt=nas motha na;lt=nas lugha;ne=neo-ionnann;approx=cha mhòr co-ionnann;times=~iomadaich;div=~roinn;eq=co-ionnann;plus=plus;minus=minus;hash=àireamh;at=aig;slash=slais;underscore=fo-loidhne;dot=puing",
    "gl": "pm=máis-menos;ge=maior ou igual a;le=menor ou igual a;gt=maior que;lt=menor que;ne=non igual;approx=case igual;times=veces;div=~división;eq=igual a;plus=máis;minus=menos;at=arroba;slash=barra;underscore=guión baixo;dot=punto",
    "hsb": "pm=plus a minus;ge=wjetše hač abo jenak wulke;le=mjeńše hač abo jenak wulke;gt=wjetše hač;lt=mjeńše hač;approx=přibližnje;times=króć;div=přez;eq=runja;plus=plus;minus=minus;hash=čisło;at=et;slash=nakósna smužka;underscore=delnja smužka;dot=dypk",
    "ia": "times=~multiplication;div=~division;plus=plus;minus=minus",
    "ig": "pm=igbakota-mwepu;ge=karịrị ma-ọbụ nha;le=pekarịrị ma-ọbụ nhara;gt=karịrị;lt=pekarịrị;ne=nhaghị nhara;approx=ofokwa nhara;div=~nkewa;eq=nhara;plus=igbakota;underscore=akara dị ala",
    "is": "pm=plús-mínus;ge=stærra en eða jafnt;le=minna en eða jafnt;gt=stærra en;lt=minna en;ne=ekki jafnt;approx=næstum jafnt;times=sinnum;div=~deiling;eq=jafnt;plus=plús;minus=mínus;hash=númer;at=hjá;slash=skástrik;underscore=undirstrik;dot=punktur",
    "jv": "pm=kurang luwih;ge=luwih gedhe utowo podho;le=luwih cilik utowo podho;gt=luwih gedhe;lt=luwih cilik;ne=ora podho;approx=meh pada;times=dipingke;div=dipara;eq=pada karo;plus=tambah;hash=angka;at=at;slash=garis mireng;underscore=garis ngisor;dot=titik",
    "kl": "times=gange;div=~division;plus=plus;minus=minus",
    "kok": "pm=अदीक-वजा;ge=यापरस व्हड वा समान;le=यापरस ल्हान वा समान;gt=यापरस व्हड;lt=यापरस ल्हान;ne=असमान;approx=अंदाजे समान;times=गुणुले;div=~भागाकार;eq=बाराबर;plus=अदीक;minus=वजा;hash=संख्या;at=ऍट;slash=स्लॅश;underscore=अधोरेख;dot=थिपको",
    "ky": "pm=плюс - минус;ge=чоң же барабар;le=кичине же барабар;gt=караганда чоң;lt=кичине;ne=барабар эмес;approx=дээрлик барабар;times=~көбөйтүү;div=~бөлүү;eq=барабар;plus=плюс;minus=минус;at=маймылча;slash=жантык сызык;underscore=төмөнкү сызык;dot=чекит",
    "mi": "times=~whakarea;div=~whakawehe;plus=tāpiri",
    "mt": "times=~immoltiplika;div=~diviżjoni;plus=plus;minus=minus",
    "nn": "ne=er ikkje lik;approx=er tilnærma lik;times=~gonge;div=~dele;plus=pluss;minus=minus",
    "nso": "times=~atiša;plus=hlakanya",
    "or": "pm=ପ୍ଲସ୍-ବିଯୁକ୍ତ;ge=ବଡ କିମ୍ବା ସମାନ;le=କମ୍ କିମ୍ବା ସମାନ;gt=ଠାରୁ ବଡ;lt=ଅପେକ୍ଷା-କମ୍;ne=ସମାନ ନୁହେଁ;approx=ପ୍ରାୟତଃ ସମାନ;times=~ଗୁଣନ;div=~ହରଣ;eq=ସମାନ;plus=ଯୁକ୍ତ;minus=ବିଯୁକ୍ତ;hash=ସଂଖ୍ୟା;slash=ସ୍ଲାସ୍;underscore=ନିମ୍ନ ରେଖା;dot=ବିନ୍ଦୁ",
    "pcm": "pm=Plọs-Maínọs;ge=Bíg-pas Ọ Íkwọl;le=Smọ́l-pas Ọ Íkwọl;gt=Bíg-pas;lt=Smọ́l-pas;ne=Nọ́ Dé Íkwọl;approx=Dé Niálí Íkwọl;times=Taims;div=~Divaid;eq=Íkwọ́ls To;plus=Plọs;minus=Maínọs;hash=Nọ́mba;at=At;slash=Slash;underscore=Ọndadash;dot=Dọt",
    "ps": "pm=جمع منفي;ge=لوی یا مساوي;le=لږ یا مساوي;ne=مساوي نه;approx=نږدې مساوي;times=ضرب;div=تقسيم;eq=مساوي;plus=جمع;minus=منفي;hash=شمېره;slash=سلیش;underscore=ټیټه کرښه;dot=ډوټ",
    "qu": "pm=yapana qichuna;ge=aswan hatun kayhina utaq kikin;le=pisi kayhin utaq kikin;gt=aswan hatun kayhina;lt=pisi kayhina;times=~mirachiy;div=~rakiy;eq=kikin;plus=yapana;hash=yupay;at=arroba;underscore=uran siqi;dot=chiku",
    "quc": "times=~k’iyarisanem;div=~jachanem;plus=mulinem",
    "rm": "pm=plusminus;ge=pli grond che u egual;le=pli pitschen che u egual;gt=pli grond che;lt=pli pitschen che;ne=betg egual;approx=bunamain egual;times=giadas;div=~divisiun;eq=egual;plus=plus;minus=minus;at=at;slash=stritg diagonal;underscore=sutstritg;dot=punct",
    "sc": "ge=prus mannu o uguale;times=pro;div=~divisione;plus=prus;minus=mancu",
    "shn": "pm=လေႃး-ထွၼ်;ge=ယႂ်ႇလိူဝ် ႁိုဝ် ၽဵင်ႇ;le=လဵၵ်ႉလိူဝ် ႁိုဝ် ၽဵင်ႇ;gt=ယႂ်ႇလိူဝ်;lt=လဵၵ်ႉလိူဝ်;ne=ဢမ်ႇၽဵင်ႇၵၼ်;approx=ၸမ်ၽဵင်ႇၵၼ်;times=ၵုၼ်း;div=ၸႅၵ်ႇ;eq=ၽဵင်ႇ;plus=လေႃး;minus=ထွၼ်;hash=မၢႆ;underscore=ထႅဝ်တႂ်ႈ;dot=ၸုတ်း",
    "snd": "pm=واڌو-ڪاٽو;ge=کان-وڏو يا برابر;le=کان-ننڍو يا برابر;gt=کان وڏو;lt=کان-ننڍو;approx=تقريبن برابر;times=ضرب;div=~ونڊ;eq=برابر;plus=واڌو;minus=ڪاٽو;hash=نمبر;at=ايٽ;slash=سليش;dot=ڊاٽ",
    "so": "pm=balaas-maynas;ge=ka weyn ama u dhigma;le=ka yar ama la mid ah;gt=ka wayn;lt=ka yar;ne=aan la mid ahayn;approx=ku dhawaad la mida;times=ku dhufo;div=~qaybi;eq=la mida;plus=lagu daray;minus=laga jaray;hash=lambar;slash=islaash;underscore=xariiq hoose;dot=dhibic",
    "tg": "times=~зарб;div=~тақсим;plus=ҷамъ",
    "tk": "pm=goşmak - aýyrmak;ge=uludyr ýa-da deňdir;le=kiçidir ýa-da deňdir;gt=uludyr;lt=kiçidir;ne=deň däldir;approx=takmynan deňdir;times=~köpeltmek;div=~bölmek;eq=deňdir;plus=goşmak;minus=minus;at=itjagaz;slash=ýapgyt çyzyk;underscore=aşaky çyzyk;dot=nokat",
    "tn": "times=~atisa;div=~arola;plus=tlhakanya",
    "to": "pm=tānaki-kole;ge=lahihake pe tatau;le=siʻihifo pe tatau;gt=lahihake;lt=siʻihifo;ne=taʻetatau;approx=meimeitatau;times=liunga;div=vahevahe;eq=tatau;plus=tānaki;minus=kole;at=hiku vilovilo;slash=kohimuʻa;underscore=kohi hifo;dot=toti",
    "ug": "times=~كۆپەيتىش;div=~بۆلۈش;plus=قوشۇش",
    "ur": "pm=جمع منفی;ge=سے بڑا یا مساوی;le=سے کم یا مساوی;gt=سے بڑا;lt=سے کم;ne=غیر مساوی;approx=تقریباً مساوی;times=ضرب;div=تقسیم;eq=برابر;plus=جمع;minus=منفی;hash=نمبر;at=ایٹ;slash=سلیش;dot=ڈاٹ",
    "wo": "times=~fuul;div=~xaajale;plus=yokk",
    "yo": "pm=àfikún-ìyọkúrò;ge=tóbi ju tàbí jẹ́;le=kére sí tàbí jẹ́;gt=tóbi ju;lt=kére sí;times=lọ́nà;div=~ìpín;eq=jẹ́;plus=àfikún;hash=nọ́nbà;slash=síláṣì;underscore=ìlà ìsàlẹ̀;dot=dọ́tì",
}
# annotations that are another thing in the language, or only the name of the sign
NOT = {
    "cic": {"duration_form": "the words name one hour"},
    "ig": {"duration_form": "ọtụtụ awa is 'many hours'", "slash": "kewa is 'divide'", "times": "otutu akara is the name of the sign"},
    "kok": {"deg": "पदवी is an academic degree"},
    "yo": {"ne": "láà jẹ̀ is no phrase of the language", "approx": "láti jẹ̀ is no phrase of the language"},
    "snd": {"ne": "اڻ پورو is 'incomplete'"},
    "ga": {"ne": "míchothrom is 'uneven'"},
    "qu": {"ne": "ama kikinkaq is a prohibition", "approx": "kikinña is 'already the same'"},
    "cv": {"ge": "only 'larger', the 'or equal' is missing", "le": "only 'smaller', the 'or equal' is missing", "approx": "only 'equal'"},
    "or": {"at": "ସାଇନ୍ ଇନ୍ is 'sign in'"},
    "ps": {"gt": "two pieces around the thing compared", "lt": "two pieces around the thing compared"},
    "mi": {"minus": "tango is 'take away'"}, "tg": {"minus": "тарҳ is 'subtraction'"}, "ug": {"minus": "ئېلىش is 'subtraction'"}, "wo": {"minus": "wàññi is 'take away'"},
    "nso": {"minus": "ntšha is 'take away'"}, "tn": {"minus": "ntsha is 'take away'"}, "quc": {"minus": "elesanem is 'take away'"},
    # cut short in CLDR (an old limit of the field)
    "lub": {"abbr": "cut short in CLDR"}, "ksf": {"abbr": "cut short in CLDR"}, "yav": {"abbr": "cut short in CLDR"}, "ewo": {"abbr": "cut short in CLDR"},
    "cop": {"million_abbr": "English words"},
    "mai": {"amp": "और is Hindi"},
}
NOT["ug"]["amp"] = "'and' is English"
NOT["yo"]["minus"] = "ìyọkúrò is 'subtraction'"
NOT["ig"]["minus"] = "mwepụ is 'subtraction'"
NOT["jv"] = {"minus": "kurang is 'less, take away'"}
# their rule files write the words with all vowels, for the reader
SOUNDED = {"fa", "prs", "ps", "ur"}
DRAFT = {"unconfirmed", "provisional"}
OWN = re.compile(r"CLDR [\d.]+ common/(main|annotations)/\w+\.xml|data/rules/[\w-]+\.rules|data/dates\.txt(, from main)?")
HEAD = "# key\twords\tnote\tsource. CLDR "
CATS = ["zero", "one", "two", "few", "many", "other"]
ORDER = "pm ge le gt lt ne approx times times_dim div eq plus minus hash percent permille degc degf deg at amp slash underscore dot dash colon_scale colon_score range range_date sq2 cube decimal thousands half quarter date_order date_form months weekdays time_form duration_form abbr million_abbr usd eur gbp".split()
RULE = {"percent": "%", "deg": "°", "amp": "&", "plus": "+", "eq": "=", "at": "@", "hash": "№"}


def text(e):
    return e.text.strip() if e is not None and e.text and e.text != "↑↑↑" and e.get("draft") not in DRAFT else None


def norm(s):
    """for comparisons: ε and ɛ, apostrophes, spaces around hyphens"""
    s = unicodedata.normalize("NFC", s).translate(str.maketrans("ε’ʼʻăĕ", "ɛ'''ӑӗ")).lower()
    return re.sub(r"\s*-\s*", " ", s).replace("  ", " ").strip()


def bare(s):
    s = unicodedata.normalize("NFD", norm(re.sub(r"\{\}", "", s)))
    return re.sub(r"[^\w]", "", "".join(c for c in s if not unicodedata.combining(c)))


def spelled(code, s):
    """the ordinary spelling: letters of the script, plain space instead of a hyphen between two words, small letters"""
    s = s.replace("\xa0", " ").replace("\u202f", " ")
    if code == "ak":
        s = s.replace("ε", "ɛ").replace("Ε", "Ɛ").replace("ԑ", "ɛ").replace("ͻ", "ɔ")
    if code == "agq":
        s = s.replace("ʔ", "ʼ")
    if code == "aii":
        s = s.replace("ܖ", "ܪ")
    if code == "cv":
        s = s.translate(str.maketrans("ăĕĂĔçÇ", "ӑӗӐӖҫҪ"))
    return re.sub(r"\s+", " ", s).strip()


def isword(s):
    """no digits, signs or abbreviations inside"""
    w = re.sub(r"\{\w*\}", "", s)
    return bool(w.strip()) and not re.search(r"[\d£$€%#/().]", w) and not any(len(x) > 1 and x.isupper() and not "Ꭰ" <= x[0] <= "Ᏽ" for x in re.findall(r"\w+", w))


def plurals(e, tag):
    d = {}
    for p in e.findall(tag):
        if not p.get("case") and not p.get("gender") and text(p):
            d[p.get("count") or "other"] = text(p)
    return d


def forms(d, mark="{0}"):
    """a row of words from the plural forms: `{}` where the number stands if it is not first; (words, categories)"""
    d = {k: v for k, v in d.items() if k in CATS}
    if "other" not in d or mark not in d["other"]:
        return None
    first = d["other"].startswith(mark)
    out = {}
    for k in CATS:
        if k in d:
            v = d[k] if mark in d[k] else (mark + " " + d[k] if first else d[k] + " " + mark)
            v = v.replace(mark, "" if first else "{}")
            out[k] = re.sub(r"\s+", " ", v.replace("{}", " {} ")).strip(" \xa0")
    if len(set(out.values())) == 1:
        return out["other"], ""
    return "|".join(out.values()), "forms: " + "|".join(out)


def header(code):
    s = open(f"{ROOT}/data/rules/{code}.rules", encoding="utf8").read()
    clean = lambda v: re.split(r"\s+//", v)[0].strip()
    h = {m[1]: clean(m[2]) for m in re.finditer(r"^(\w+) *= *(.*)$", re.split(r"^\[", s, maxsplit=1, flags=re.M)[0], re.M)}
    sec = re.search(r"^\[symbols\].*?\n(.*?)(?=^\[|\Z)", s, re.M | re.S)
    sym = {l[0]: clean(l[1:].strip()[1:]) for l in (sec[1].splitlines() if sec else []) if l and not l.startswith("//") and l[1:].strip().startswith("=")}
    num = re.search(r"^\[num\].*?\n(.*?)(?=^\[|\Z)", s, re.M | re.S)
    return h, sym, num[1] if num else ""


def dates():
    d = {}
    for l in open(f"{ROOT}/data/dates.txt", encoding="utf8"):
        p = l.rstrip("\n").split("\t") if "\t" in l else None
        if p and not l.startswith("//"):
            d[p[0]] = [p[1]] + p[2].split("|")
    return d


def date_form(p):
    """CLDR pattern -> the pattern of the table, with the part of the year in square brackets"""
    tok, i = [], 0
    for m in re.finditer(r"'([^']*)'|(d+|M+|y+)|([^'dMy]+)", p):
        if m[2]:
            tok.append(({"d": "{d}", "M": "{month}", "y": "{year}"}[m[2][0]], True))
        else:
            tok.append((m[1] if m[1] is not None else m[3], False))
    s = "".join(t for t, _ in tok)
    s = re.sub(r"\(([^)]*)\)", r"\1", s).replace("\xa0", " ")
    s = re.sub(r"\{d\}\.(?= )", "{day_ord}", s)
    if s.count("{year}") != 1 or s.count("{month}") != 1 or not re.search(r"\{d(ay_ord)?\}", s):
        return None
    y, first, last = s.index("{year}"), min(s.index("{month}"), s.index("{d")), max(s.index("{month}"), s.index("{d"))
    if y > last:
        e = s.index("}", last) + 1
        # an ending written on to the day or month stays with it
        while e < y and not (s[e].isspace() or s[e] in ",،/"):
            e += 1
        s = s[:e] + "[" + s[e:] + "]"
    elif y < first:
        s = "[" + s[:first] + "]" + s[first:]
    else:
        return None
    s = re.sub(r"[,،/.]", " ", s)
    s = re.sub(r" +", " ", s)
    return s if not re.search(r"[\d]", s) else None


def order(p):
    s = re.sub(r"'[^']*'", "", p)
    at = sorted((s.find(c), c.lower()) for c in "dMy" if c in s)
    o = "".join(c for _, c in at)
    return o if o in ("dmy", "mdy", "ymd") else None


def table(code, cldr, have):
    loc = FILE.get(code, code.replace("-", "_"))
    h, sym, num = header(code)
    rows, diff = {}, []

    def put(key, words, note="", src="main"):
        if key in rows:
            return
        words = spelled(code, words)
        rows[key] = (words, note, src)

    def unknown(key, note, src):
        rows.setdefault(key, ("unknown", note, src))

    f = f"{cldr}/common/main/{loc}.xml"
    t = ET.parse(f).getroot() if os.path.exists(f) else ET.Element("ldml")
    # signs
    ann = {}
    f = f"{cldr}/common/annotations/{loc}.xml"
    if os.path.exists(f):
        for a in ET.parse(f).getroot().iter("annotation"):
            if text(a):
                ann.setdefault(a.get("cp"), []).append((a.get("type") or "words", text(a)))
    said = dict(x.split("=", 1) for x in SAID.get(code, "").split(";") if x)
    for key, cps in SIGN.items():
        got = [(c, y, v) for c in cps for y, v in ann.get(c, [])]
        name = " / ".join(v for _, y, v in got if y == "tts")
        if key in said:
            w = said[key].lstrip("~")
            if not any(re.search(r"(?<!\w)" + re.escape(norm(w)) + r"(?!\w)", norm(v)) for _, _, v in got):
                sys.exit(f"{code} {key}: {w} is not in the annotations of {cps}")
            w = re.sub(r"\s*-\s*", " ", w) if key == "pm" else w
            put(key, w if code == "chr" else w.lower(), "name of the operation" if said[key][0] == "~" else "", "annotations")
        elif key in NOT.get(code, {}) and got:
            unknown(key, NOT[code][key], "annotations")
        elif name:
            unknown(key, f"name of the sign or unclear: {name}", "annotations")
    # units
    long = t.find("units/unitLength[@type='long']")
    for u in [] if long is None else long.findall("unit"):
        key = {"concentr-percent": "percent", "concentr-permille": "permille", "temperature-celsius": "degc", "temperature-fahrenheit": "degf", "angle-degree": "deg", "area-square-meter": "sq2", "volume-cubic-meter": "cube"}.get(u.get("type"))
        if key:
            r = forms(plurals(u, "unitPattern"))
            if r and isword(r[0]):
                put(key, r[0], r[1])
            elif not r and key in ("sq2", "cube", "degc", "degf") and (n := text(u.find("displayName"))) and isword(n) and "/" not in n:
                put(key, n, "name of the unit, no pattern")
    if "percent" not in rows and code == "gl":
        put("percent", "por cento", "", "main, name of the unit: tanto por cento")
    for key, cp in ("percent", "%"), ("permille", "‰"), ("deg", "°"):
        v = next((v for y, v in ann.get(cp, []) if y == "tts"), None)
        if v and key not in rows and key not in NOT.get(code, {}) and isword(v) and code not in ("chr", "cy", "so", "gl", "ig", "blo"):
            put(key, v, "", "annotations")
        elif v and key in NOT.get(code, {}):
            unknown(key, NOT[code][key], "annotations")
    hm = {k: forms(plurals(u, "unitPattern")) for k in ("hour", "minute") if long is not None and (u := long.find(f"unit[@type='duration-{k}']")) is not None}
    if hm.get("hour") and hm.get("minute"):
        w = [x[0].split("|")[-1] for x in (hm["hour"], hm["minute"])]
        w = [(x if "{}" in x else "{} " + x).replace("{}", "{%s}" % c) for x, c in zip(w, "hm")]
        n = "; ".join(f"{k} {v[1]} {v[0]}" for k, v in hm.items() if v[1])
        if "duration_form" in NOT.get(code, {}):
            unknown("duration_form", NOT[code]["duration_form"], "main")
        elif all(isword(x) for x in w):
            put("duration_form", " ".join(w), n)
    # and
    for p in t.findall("listPatterns/listPattern"):
        if p.get("type") is None:
            v = next((text(x) for x in p if x.get("type") == "2"), None)
            w = re.fullmatch(r"\{0\}(.*)\{1\}", v) if v else None
            if w and "amp" in NOT.get(code, {}):
                unknown("amp", NOT[code]["amp"], "main")
            elif w and w[1].strip(" ,") and isword(w[1]) or code == "cy" and w:
                put("amp", w[1].replace("(c)", ""), "written on to the next word" if not w[1].endswith((" ", "\xa0")) and code == "aii" else "")
    # currencies
    for cur in ("USD", "EUR", "GBP"):
        c = t.find(f"numbers/currencies/currency[@type='{cur}']")
        if c is None:
            continue
        d = {n.get("count") or "name": text(n) for n in c.findall("displayName") if text(n)}
        fs = [d[k] for k in CATS if k in d] or [d[k] for k in ("name",) if k in d]
        if not fs:
            continue
        key = cur.lower()
        if not all(isword(x) for x in fs):
            unknown(key, "an abbreviation in it: " + "|".join(dict.fromkeys(fs)), "main")
        elif len(set(fs)) == 1:
            put(key, fs[0])
        else:
            put(key, "|".join(fs), "forms: " + "|".join(k for k in CATS if k in d))
    # millions
    ent, cats, seen, short = [], set(), {}, {}
    for size, base in ("1000000000", "bn"), ("1000000", "M"):
        def got(length):
            e = t.find(f"numbers/decimalFormats[@numberSystem='latn']/decimalFormatLength[@type='{length}']/decimalFormat")
            d = {p.get("count"): text(p) for p in e.findall("pattern") if p.get("type") == size and text(p)} if e is not None else {}
            d = {k: v.replace("'", "") for k, v in d.items()}
            return forms(d, "0") if all(v.count("0") == 1 for v in d.values()) else None
        w, s = got("long"), got("short")
        if w and isword(w[0]) and w[0] != (s or [""])[0] and re.search(r"\w{3}", w[0]):
            w = (w[0] if w[0].strip() else "", w[1])
            # M is the short form of a thousand millions in some languages (jv)
            if base == "M" and short.get("1000000000") == "M":
                ent.append(f"M={seen['1000000000']}")
            else:
                ent.append(f"{base}={w[0]}")
            cats.add(w[1])
            seen[size] = w[0]
            short[size] = s[0] if s else ""
            for a in dict.fromkeys(s[0].split("|") if s else []):
                a = a.strip().rstrip(".")
                if a and "{}" not in a and "." not in a and a not in ("M", "bn", w[0]) and bare(a) and a not in w[0].split("|"):
                    ent.append(f"{a}={w[0]}")
    if "million_abbr" in NOT.get(code, {}):
        unknown("million_abbr", NOT[code]["million_abbr"], "main")
    elif ent:
        # two sizes must not have the same letters
        k = collections.Counter(e.split("=")[0] for e in ent)
        ent = [e for e in ent if k[e.split("=")[0]] == 1]
        put("million_abbr", ";".join(ent), "; ".join(sorted(c for c in cats if c)))
        for size, w in seen.items():
            if num and not any(bare(x) and bare(x)[:4] in bare(num) for x in w.split("|")):
                diff.append((code, size, "no such word in [num]", w))
    # separators
    s = t.find("numbers/symbols[@numberSystem='latn']")
    if s is not None and text(s.find("group")):
        put("thousands", "", "")
        g = s.find("group").text
        rows["thousands"] = ({"\xa0": "space", "\u202f": "space", " ": "space"}.get(g, g), "", "main")
    # dates
    g = t.find("dates/calendars/calendar[@type='gregorian']")
    if g is not None:
        pat = {w: text(g.find(f"dateFormats/dateFormatLength[@type='{w}']/dateFormat/pattern")) for w in ("long", "short")}
        o = next((order(pat[w]) for w in ("short", "long") if pat[w] and order(pat[w])), None)
        if o:
            put("date_order", o, "" if pat["short"] else "from the long pattern")
        own = have.get(code) if "_" not in FILE.get(code, "") else None
        wide = [text(x) for x in g.findall("months/monthContext[@type='format']/monthWidth[@type='wide']/month")]
        months = own[1:] if own and len(own) == 13 else wide
        if len(months) == 12 and all(m and not re.search(r"[\d#;,]", m) for m in months):
            put("months", ";".join(months), "", "data/dates.txt, from main" if months is not wide and months != wide else "main")
        if own and "{n}" not in own[0]:
            p = "".join({"{d}": "d", "{m}": "MMMM", "{y}": "y"}.get(x, "'" + x.replace("'", "’") + "'" if x and not re.fullmatch(r"[. ,]+", x) else x) for x in re.split(r"(\{[dmy]\})", own[0]))
            w = date_form(p)
            src = "data/dates.txt"
        else:
            w, src = (date_form(pat["long"]) if pat["long"] else None), "main"
        if w and pat["long"] and re.match(r"d\. ?M", pat["long"]):
            w = w.replace("{d}", "{day_ord}")
        if w and code == "gd":
            w = w.replace("{d}mh", "{day_ord}")
        if w and "months" in rows:
            put("date_form", w, "day as an ordinal (a period in the pattern)" if "{day_ord}" in w and code != "gd" else "", src)
        wd = {w: [text(x) for x in sorted(g.findall(f"days/dayContext[@type='format']/dayWidth[@type='{w}']/day"), key=lambda x: "mon tue wed thu fri sat sun".split().index(x.get("type")))] for w in ("abbreviated", "wide", "short")}
        if len(wd["wide"]) == 7 and all(wd["wide"]) and not re.search(r"\d", "".join(wd["wide"])):
            e = []
            for i, full in enumerate(wd["wide"]):
                sh = dict.fromkeys(x[i].strip().rstrip(".") for x in (wd["abbreviated"], wd["short"]) if len(x) == 7 and all(x))
                sh = [x for x in sh if x and x != full]
                e.append("|".join(sh) + "=" + full if sh else "")
            if all(e):
                put("weekdays", ";".join(e))
            shorts = [y for x in e for y in x.split("=")[0].split("|") if y]
            if len(set(shorts)) < len(shorts):
                rows["weekdays"] = ("unknown", "two days have the same short form", "main")
        ab, nm = ([text(x) for x in g.findall(f"eras/{w}/era") if not x.get("alt")] for w in ("eraAbbr", "eraNames"))
        e = [f"{a}={n}" for a, n in zip(ab, nm) if a and n and "." in a and len(bare(a)) > 1 and isword(n) and a != n and not re.search(r"Domini|Before|After", n)]
        if e and "abbr" in NOT.get(code, {}):
            unknown("abbr", NOT[code]["abbr"], "main")
        elif e:
            put("abbr", ";".join(e), "eras")
        tm = text(g.find("timeFormats/timeFormatLength[@type='short']/timeFormat/pattern"))
        if code == "dz" and tm:
            put("time_form", re.sub(r"\s+", " ", re.sub(r"\bh+\b", "{h}", re.sub(r"\bmm\b", "{m}", tm)).replace(" a", "")).strip())
        iv = text(g.find("dateTimeFormats/intervalFormats/intervalFormatFallback"))
        w = re.fullmatch(r"\{0\}\s*(\w[\w ]*?)\s*\{1\}", iv) if iv else None
        if w:
            put("range", w[1], "pattern of intervals")
            put("range_date", w[1], "pattern of intervals")
    for k in UNREAD.get(code, "").split():
        rows[k] = ("unknown", f"CLDR: {rows[k][0]}; a letter that the rule file does not read", rows[k][2])
        if k == "months" and "date_form" in rows:
            del rows["date_form"]
    kept = {}
    if os.path.exists(f := f"{ROOT}/data/signs/{code}.tsv"):
        for l in open(f, encoding="utf8"):
            k = l.rstrip("\n").split("\t")
            if not l.startswith("#") and len(k) > 3 and not all(OWN.fullmatch(x) for x in k[3].split("; ")):
                kept[k[0]] = tuple(k[1:4])
    rows |= kept
    # words of the rule file win, unless it is written in a sounded spelling
    if rows:
        own = {k: sym[c] for k, c in RULE.items() if c in sym} | {k: h[k] for k in ("minus", "range", "times", "decimal") if h.get(k)}
        for k, c in ("usd", "$"), ("eur", "€"), ("gbp", "£"):
            if c in sym:
                own[k] = sym[c]
        if code not in SOUNDED:
            for k, w in own.items():
                r = rows.get(k)
                if k in kept:
                    continue
                if r and r[0] != "unknown" and any(bare(x) == bare(w) for x in r[0].split("|")):
                    # accents, capitals and vowel signs as in the rule file
                    fs = [("{} " if x.startswith("{}") else "") + w + (" {}" if x.endswith("{}") else "") if bare(x) == bare(w) else x for x in r[0].split("|")]
                    rows[k] = ("|".join(fs), r[1], r[2] + "; rule file")
                    continue
                if r and r[0] != "unknown":
                    diff.append((code, k, w, r[0]))
                    rows[k] = (w, f"CLDR: {r[0]}", "rule file")
                else:
                    rows[k] = (w, r[1] if r and "name of the sign" not in r[1] and "abbreviation in it" not in r[1] else "", "rule file")
    return rows, diff


def main():
    cldr = sys.argv[1]
    version = re.search(r'cldrVersion CDATA #FIXED "([\d.]+)"', open(f"{cldr}/common/dtd/ldml.dtd").read())[1]
    have, stats, diffs = dates(), collections.Counter(), []
    codes = sys.argv[2:] or sorted(set(os.path.basename(f)[:-6] for f in glob.glob(f"{ROOT}/data/rules/*.rules")) - SCRIPT - HAND)
    os.makedirs(f"{ROOT}/data/signs", exist_ok=True)
    n = 0
    for code in codes:
        rows, diff = table(code, cldr, have)
        if not any(r[0] != "unknown" and not r[2].startswith(("rule file", "data/dates")) for r in rows.values()):
            continue
        n += 1
        diffs += diff
        f = f"{ROOT}/data/signs/{code}.tsv"
        notes = [l for l in open(f, encoding="utf8") if l.startswith("#")] if os.path.exists(f) else []
        with open(f, "w", encoding="utf8") as o:
            if not notes or notes[0].startswith(HEAD):
                notes = notes[1:]
                o.write(f"# key\twords\tnote\tsource. CLDR {version} = Unicode CLDR {version} (Unicode License v3), rows made by tools/cldr_signs.py; rows of other sources are written by hand\n")
            o.writelines(notes)
            for k in sorted(rows, key=lambda k: ORDER.index(k) if k in ORDER else len(ORDER)):
                w, note, src = rows[k]
                src = "; ".join({"main": f"CLDR {version} common/main/{FILE.get(code, code)}.xml", "annotations": f"CLDR {version} common/annotations/{FILE.get(code, code)}.xml", "rule file": f"data/rules/{code}.rules"}.get(x, x) for x in src.split("; "))
                o.write("\t".join(x.replace("\t", " ") for x in (k, w, note, src)) + "\n")
                if w != "unknown":
                    stats[k] += 1
    print(n, "languages;", ", ".join(f"{k} {v}" for k, v in stats.most_common()), file=sys.stderr)
    for d in diffs:
        print("\t".join(d))


if __name__ == "__main__":
    main()
