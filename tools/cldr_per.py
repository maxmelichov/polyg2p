"""Writes data/per.tsv: how a language says `/` between an amount and what it is counted by (5 €/kg, 120 mg/dl, 300 kcal/100 g).

uv run tools/cldr_per.py CLDR_CHECKOUT          (a sparse checkout with common/main)

Source: Unicode CLDR, common/main/<code>.xml, units: `perUnitPattern` of the long names ({0} pro Kilogramm). For a unit without one the
words before the name of a unit of the same kind and the name in the same case (na kilogram: na decylitr), or the pattern of `compoundUnit
type="per"`. The symbols are those of the short and narrow names. Drafts that nobody confirmed are left out, and so are the patterns
that keep the slash. HAND has what the CLDR has no words for: the person and the piece, and the languages whose patterns are a slash.
"""
import glob
import os
import re
import sys
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DRAFT = {"unconfirmed", "provisional"}
UP = "↑↑↑"
# symbols that every language writes, the unit, the unit whose pattern it follows; of two units with one symbol the first is meant
UNITS = [
    ("kg", "mass-kilogram", None), ("g", "mass-gram", "mass-kilogram"), ("mg", "mass-milligram", "mass-kilogram"),
    ("l,L", "volume-liter", None), ("ml,mL", "volume-milliliter", "volume-liter"), ("cl,cL", "volume-centiliter", "volume-liter"), ("dl,dL", "volume-deciliter", "volume-liter"),
    ("m²,m2", "area-square-meter", None), ("cm²,cm2", "area-square-centimeter", "area-square-meter"), ("km²,km2", "area-square-kilometer", "area-square-meter"), ("ha", "area-hectare", "area-square-meter"),
    ("m³,m3", "volume-cubic-meter", "area-square-meter"), ("cm³,cm3", "volume-cubic-centimeter", "volume-cubic-meter"),
    ("km", "length-kilometer", "length-meter"), ("m", "length-meter", None), ("cm", "length-centimeter", "length-meter"),
    ("h", "duration-hour", None), ("min", "duration-minute", None), ("s", "duration-second", None),
    ("", "duration-day", None), ("", "duration-week", None), ("", "duration-month", None), ("", "duration-quarter", None), ("", "duration-year", None), ("", "duration-night", None),
]
TIME = "duration-"
CYRILLIC = {"kg": "кг", "g": "г", "mg": "мг", "l,L": "л", "ml,mL": "мл", "cl,cL": "сл", "dl,dL": "дл", "m²,m2": "м²,м2", "cm²,cm2": "см²,см2", "km²,km2": "км²,км2", "ha": "га", "m³,m3": "м³,м3", "cm³,cm3": "см³,см3", "km": "км", "m": "м", "cm": "см"}
ARABIC = {"kg": "كغ,كجم,كغم,كلغ", "g": "غ,غم,جم", "mg": "ملغ,ملجم,مغ", "l,L": "ل", "ml,mL": "مل", "m²,m2": "م²,م2", "km²,km2": "كم²,كم2", "m³,m3": "م³,م3", "km": "كم", "m": "م", "cm": "سم"}
LOCALE = {"nb": "no", "zh-tw": "zh_Hant", "pt-pt": "pt_PT", "en-gb": "en_GB", "en-au": "en_AU"}
PARENT = {"nn": "no", "pt_PT": "pt", "en_GB": "en", "en_AU": "en", "hyw": "hy"}
SKIP = {"he", "yi"}
# the preposition of compoundUnit takes the accusative (hu says per with the nominative)
ACCUSATIVE = {"de", "el"}
# a price is said with another word than a rate: the words before the accusative, and whether also before a time
PRICE = {"pl": ("za", True), "cs": ("za", False), "sk": ("za", False), "ru": ("за", False), "uk": ("за", False), "be": ("за", False), "lt": ("už", False), "lv": ("par", False)}

# code: symbols=words[|words after money]; `{}` is the amount where it is not first, `#` a number and its unit after the slash.
# The nouns: the dictionaries of each language; vi: trên and the names in src/units; hr: the CLDR of bs (po + locative) and na sat as in
# src/units; tr: başına and the locative of a time; fi: the partitive of the CLDR and kohti; lt: the dative, of a volume the locative.
HAND = {
    "en": "t,tonne=per tonne;lb,pound=per pound;oz,ounce=per ounce;ft,foot=per foot;sq ft,ft²,ft2=per square foot;gal,gallon=per gallon;mi,mile=per mile;person=per person;head=per head;piece,pc=per piece;mo,mo.=per month;yr,yr.=per year;hr,hr.=per hour;wk,wk.=per week;sq m=per square meter",
    "de": "t,Tonne=pro Tonne;Nacht=pro Nacht;Person,Pers.=pro Person;Kopf=pro Kopf;Stück,Stk.,Stk,St.=pro Stück;qm=pro Quadratmeter;Std.,Std=pro Stunde;Min.=pro Minute;Sek.=pro Sekunde;Mt.=pro Monat;kWh=pro Kilowattstunde",
    "nl": "t,ton=per ton;persoon,pers.=per persoon;stuk,st.=per stuk;u,uur=per uur;kWh=per kilowattuur",
    "fr": "t,tonne=par tonne;personne,pers.=par personne;pièce=par pièce;hab.,habitant=par habitant;kWh=par kilowattheure",
    "es": "t,tonelada=por tonelada;persona,pers.=por persona;unidad,ud.,ud,u.=por unidad;kWh=por kilovatio hora",
    "it": "t,tonnellata=per tonnellata;persona,pers.=a persona;pezzo,pz.,pz=al pezzo;kWh=per chilowattora",
    "pt": "t,tonelada=por tonelada;pessoa=por pessoa;unidade,un.,un=por unidade;kWh=por quilowatt-hora",
    "ca": "t,tona=per tona;persona,pers.=per persona;unitat,u.=per unitat;kWh=per quilowatt hora",
    "gl": "persoa=por persoa;unidade=por unidade",
    "ro": "t,tonă=pe tonă;persoană,pers.=pe persoană;bucată,buc.,buc=pe bucată;kWh=pe kilowatt-oră",
    "pl": "t,tona,tonę=na tonę|za tonę;osoba,osobę,os.,os=na osobę|za osobę;sztuka,sztukę,szt.,szt=na sztukę|za sztukę;dzień=na dzień|za dzień;noc=na noc|za noc;godz.,godz=na godzinę|za godzinę;kWh=na kilowatogodzinę|za kilowatogodzinę",
    "cs": "t,tuna,tunu=na tunu|za tunu;osoba,osobu,os.=na osobu|za osobu;kus,ks=na kus|za kus;noc=za noc;hod.,hod=za hodinu;měs.=za měsíc;kWh=na kilowatthodinu|za kilowatthodinu",
    "sk": "t,tona,tonu=na tonu|za tonu;osoba,osobu,os.=na osobu|za osobu;kus,ks=na kus|za kus;noc=za noc;hod.,hod=za hodinu;mes.=za mesiac;kWh=na kilowatthodinu|za kilowatthodinu",
    "ru": "t,т,тонна,тонну=на тонну|за тонну;чел.,чел,человек,человека=на человека|за человека;шт.,шт,штука,штуку=на штуку|за штуку;ночь,ноч.=за ночь;сут.,сут,сутки=в сутки;кв.м,кв. м=на квадратный метр|за квадратный метр;час=в час;кВт·ч,кВтч=на киловатт-час|за киловатт-час",
    "uk": "t,т,тонна,тонну=на тонну|за тонну;ос.,особа,особу=на особу|за особу;чол.,людину=на людину|за людину;шт.,шт,штука,штуку=на штуку|за штуку;ніч=за ніч;h,год,год.,година,годину=за годину;min,хв,хв.,хвилина,хвилину=за хвилину;s,с,секунда,секунду=за секунду;добу=на добу;кв.м,кв. м=на квадратний метр|за квадратний метр;кВт·год=на кіловат-годину|за кіловат-годину",
    "be": "t,т,тона,тону=на тону|за тону;чал.,чалавек,чалавека=на чалавека|за чалавека;шт.,шт,штука,штуку=на штуку|за штуку;ноч=за ноч",
    "bg": "t,т,тон=на тон;човек=на човек;брой,бр.=за брой;нощ=на нощ",
    "sl": "t,tona,tono=na tono;oseba,osebo,os.=na osebo;kos=na kos;noč=na noč;dan=na dan",
    "hr": "t,tona=po toni;kg=po kilogramu;g=po gramu;mg=po miligramu;l,L=po litri;ml,mL=po mililitru;dl,dL=po decilitru;m²,m2=po kvadratnom metru;km²,km2=po kvadratnom kilometru;ha=po hektaru;m³,m3=po kubnom metru;m=po metru;km=po kilometru;h,sat=na sat;min=u minuti;s=u sekundi;dan=na dan;tjedan=na tjedan;mjesec,mj.=na mjesec;godina,god.=na godinu;noć=po noći;noćenje=po noćenju;osoba,osobi,os.=po osobi;komad,kom.,kom=po komadu;#=na #",
    "hu": "#=per #;t,tonna=per tonna;fő=per fő;db=per darab;éj,éjszaka=per éjszaka;négyzetméter=per négyzetméter",
    "el": "t,τόνο=ανά τόνο;άτομο=ανά άτομο;τεμ.,τεμάχιο=ανά τεμάχιο;βράδυ=ανά βράδυ;ώρα=ανά ώρα;λεπτό=ανά λεπτό",
    "tr": "t,ton=ton başına {};kg,kilogram=kilogram başına {};kilo=kilo başına {};g,gr,gram=gram başına {};l,L,lt,litre=litre başına {};ml,mL=mililitre başına {};dl,dL=desilitre başına {};m²,m2,metrekare=metrekare başına {};m³,m3,metreküp=metreküp başına {};km²,km2=kilometrekare başına {};ha=hektar başına {};m,metre=metre başına {};km,kilometre=kilometre başına {};h,sa,sa.,saat=saatte {};min,dk,dk.,dakika=dakikada {};s,sn,sn.,saniye=saniyede {};gün=günde {};hafta=haftada {};ay=ayda {};yıl=yılda {};gece=gecede {};kişi=kişi başına {};adet,ad.=adet başına {};kWh=kilovatsaat başına {};#=# başına {}",
    "da": "t.=per time;ton=per ton;person,pers.=per person;stk.,stk,styk=per styk;nat=per nat;døgn=per døgn;kWh=per kilowatt-time",
    "nb": "tonn=per tonn;person,pers.=per person;stk.,stk,stykk=per stykk;natt=per natt;dag=per dag;kWh=per kilowattime",
    "sv": "ton=per ton;person,pers.=per person;st.,st,styck=per styck;natt=per natt;dag=per dag;tim.,tim=per timme;kWh=per kilowattimme",
    "af": "t,ton=per ton;persoon=per persoon;stuk=per stuk;nag=per nag;maand=per maand",
    "fi": "tonni=tonnia kohti;kg,kilo=kilogrammaa kohti;g=grammaa kohti;mg=milligrammaa kohti;l,L,litra=litraa kohti;ml,mL=millilitraa kohti;dl,dL=desilitraa kohti;m²,m2,neliö=neliömetriä kohti;km²,km2=neliökilometriä kohti;ha=hehtaaria kohti;m³,m3=kuutiometriä kohti;m=metriä kohti;km=kilometriä kohti;h,t,tunti=tunnissa;min=minuutissa;s=sekunnissa;pv,pv.,päivä,vrk=päivässä;vk,vko,viikko=viikossa;kk,kk.,kuukausi=kuukaudessa;v,v.,vuosi=vuodessa;yö=yössä;hlö,hlö.,henkilö=henkilöä kohti;kpl,kpl.,kappale=kappaletta kohti;kWh=kilowattituntia kohti;100 g=sataa grammaa kohti;100 ml=sataa millilitraa kohti;100 km=sataa kilometriä kohti",
    "et": "tonn=tonni kohta;mg=milligrammi kohta;ml,mL=milliliitri kohta;cl,cL=sentiliitri kohta;dl,dL=detsiliitri kohta;ha=hektari kohta;kvartal=kvartali kohta;inimene,in.=inimese kohta;tk,tk.,tükk=tüki kohta;öö=öö kohta;kWh=kilovatt-tunni kohta;100 g=saja grammi kohta;100 ml=saja milliliitri kohta;100 km=saja kilomeetri kohta",
    "lt": "t,tona=tonai|už toną;kg=kilogramui|už kilogramą;g=gramui|už gramą;mg=miligramui;l,L=litre|už litrą;ml,mL=mililitre;dl,dL=decilitre;m²,m2=kvadratiniam metrui|už kvadratinį metrą;km²,km2=kvadratiniam kilometrui;ha=hektarui|už hektarą;m³,m3=kubiniame metre|už kubinį metrą;m=metrui|už metrą;km=kilometrui|už kilometrą;h,val.,val,valanda,valandą=per valandą;min,min.=per minutę;s,sek.=per sekundę;asm.,asmuo,asmeniui=asmeniui;žm.,žmogus,žmogui=žmogui;vnt.,vnt,vienetas=vienetui|už vienetą;naktis,naktį=per naktį|už naktį;kWh=kilovatvalandei|už kilovatvalandę;100 g=šimte gramų;100 ml=šimte mililitrų;100 km=šimtui kilometrų",
    "lv": "t,tonna,tonnu=uz tonnu|par tonnu;persona,pers.=uz personu|par personu;gab.,gab,gabals=uz gabalu|par gabalu;nakts=naktī|par nakti;kWh=uz kilovatstundu|par kilovatstundu;100 g=uz simts gramiem;100 ml=uz simts mililitriem;100 km=uz simts kilometriem",
    "id": "t,ton=per ton;orang=per orang;buah,pcs=per buah;malam=per malam;kWh=per kilowatt-jam",
    "ms": "ton=setiap ton;orang=setiap orang;unit=setiap unit;malam=setiap malam",
    "vi": "tấn=trên tấn;kg=trên ki-lô-gam;g=trên gam;mg=trên mi-li-gam;l,L,lít=trên lít;ml,mL=trên mi-li-lít;dl,dL=trên đề-xi-lít;m²,m2=trên mét vuông;km²,km2=trên ki-lô-mét vuông;ha=trên héc-ta;m³,m3=trên mét khối;m=trên mét;km=trên ki-lô-mét;h,giờ=trên giờ;min,phút=trên phút;s,giây=trên giây;ngày=mỗi ngày;tuần=mỗi tuần;tháng=mỗi tháng;năm=mỗi năm;đêm=mỗi đêm;người=mỗi người;cái=mỗi cái;kWh=trên ki-lô-oát giờ;#=trên #",
    "hi": "व्यक्ति=प्रति व्यक्ति;पीस=प्रति पीस;रात=प्रति रात;घंटा,घंटे=प्रति घंटा;माह=प्रति माह;किलो,किग्रा=प्रति किलोग्राम",
    "ar": "#=لكل #;شخص,فرد=لكل شخص;قطعة=لكل قطعة;ليلة=في الليلة;كيلو=لكل كيلو",
    "ko": "dl,dL=데시리터당 {};t,톤=톤당 {};kg=킬로그램당 {};인,1인=1인당 {};명=명당 {};개=개당 {};박=1박당 {};월=한 달에 {};일=하루에 {};년=1년에 {};kWh=킬로와트시당 {};#=#당 {}",
    "ja": "t,トン=1トンあたり{};kg=1キログラムあたり{};g=1グラムあたり{};mg=1ミリグラムあたり{};l,L=1リットルあたり{};ml,mL=1ミリリットルあたり{};dl,dL=1デシリットルあたり{};m²,m2,㎡=1平方メートルあたり{};m³,m3=1立方メートルあたり{};km²,km2=1平方キロメートルあたり{};ha=1ヘクタールあたり{};m=1メートルあたり{};km=1キロメートルあたり{};h,時間,時=1時間あたり{};min,分=1分あたり{};s,秒=1秒あたり{};日=1日あたり{};週=1週間あたり{};月=1か月あたり{};年=1年あたり{};泊=1泊{};人=1人あたり{};個=1個あたり{};kWh=1キロワット時あたり{};#=#あたり{}",
    "zh": "公斤=每公斤{};l,L,升=每升{};ml,mL,毫升=每毫升{};dl,dL,分升=每分升{};m²,m2,㎡,平方米=每平方米{};m³,m3,立方米=每立方米{};km,公里=每公里{};m,米=每米{};ha,公顷=每公顷{};t,吨=每吨{};斤=每斤{};h,小时=每小时{};min,分钟=每分钟{};天,日=每天{};周=每周{};月=每月{};年=每年{};人=每人{};件=每件{};个=每个{};晚=每晚{};次=每次{}",
    "zh-tw": "ml,mL,毫升=每毫升{};公噸,噸=每公噸{};天,日=每天{};週=每週{};月=每月{};年=每年{};人=每人{};件=每件{};個=每個{};晚=每晚{};次=每次{}",
    "yue": "ml,mL,毫升=每毫升{};公噸,噸=每公噸{};天,日=每天{};週=每週{};月=每月{};年=每年{};人=每人{};件=每件{};個=每個{};晚=每晚{};次=每次{}",
    "lb": "Dag=pro Dag;Mount=pro Mount;Joer=pro Joer;Persoun=pro Persoun",
    "th": "คน=ต่อคน;ชิ้น=ต่อชิ้น;กก.=ต่อกิโลกรัม;ตร.ม.=ต่อตารางเมตร;ชม.=ต่อชั่วโมง",
}


def letters(s):
    return sum(c.isalpha() for c in s)


def load(cldr, loc, length):
    p = f"{cldr}/common/main/{loc}.xml"
    u = ET.parse(p).getroot().find(f"units/unitLength[@type='{length}']") if os.path.exists(p) else None
    return u


def text(e):
    return re.sub(r"[ \u200b]+", " ", e.text.replace("\u00a0", " ").replace("\u202f", " ")).strip() if e is not None and e.text and e.text != UP and e.get("draft") not in DRAFT else None


class Locale:
    def __init__(self, cldr, code):
        loc = LOCALE.get(code, code.replace("-", "_"))
        self.chain = [x for x in (loc, PARENT.get(loc)) if x and os.path.exists(f"{cldr}/common/main/{x}.xml")]
        self.u = {(l, k): load(cldr, l, k) for l in self.chain for k in ("long", "short", "narrow")}

    def find(self, length, path):
        """the first of the chain that says it"""
        for l in self.chain:
            u = self.u[l, length]
            if u is not None and (t := text(u.find(path))):
                return t

    def per(self, unit):
        p = self.find("long", f"unit[@type='{unit}']/perUnitPattern")
        return p.replace("{0}", "{}") if p and "/" not in p and re.search(r"[^\W\d_]{2}|[^\x00-\u2fff]", p.replace("{0}", "")) and "²" not in p and "³" not in p and "." not in p.replace("pr.", "") else None

    def one(self, unit, case=None):
        """the name after one, in a case"""
        c = f"[@case='{case}']" if case else ""
        for l in self.chain:
            u = self.u[l, "long"]
            if u is None:
                continue
            for e in u.findall(f"unit[@type='{unit}']/unitPattern[@count='one']{c}") + ([] if self.has_one(l, unit) else u.findall(f"unit[@type='{unit}']/unitPattern[@count='other']{c}")):
                if (e.get("case") or None) == case:
                    if e.text == UP and case:
                        return self.one(unit)
                    if t := text(e):
                        return t.replace("{0}", "").strip()
        if case:
            return None
        # three arrows: the short name is the name (hu nap)
        short = self.find("short", f"unit[@type='{unit}']/unitPattern[@count='one']") or self.find("short", f"unit[@type='{unit}']/unitPattern[@count='other']") or ""
        short = short.replace("{0}", "").strip()
        return self.find("long", f"unit[@type='{unit}']/displayName") or (short if letters(short) > 2 and "." not in short else None)

    def has_one(self, l, unit):
        return self.u[l, "long"].find(f"unit[@type='{unit}']/unitPattern[@count='one']") is not None

    def split(self, unit):
        """the words before the name in the pattern of a unit, and the case the name has there: ("na", accusative)"""
        p = self.per(unit)
        if not p or not p.startswith("{} "):
            return None
        for case in (None, "accusative", "dative", "genitive", "locative", "prepositional", "partitive", "ablative"):
            f = self.one(unit, case)
            if f and p[3:].endswith(" " + f):
                return p[3 : -len(f)].strip(), case

    def pattern(self, unit, like):
        if p := self.per(unit):
            return p
        name = self.one(unit)
        if not name or "/" in name or len(name) < 2:
            return None
        if like and (s := self.split(like)):
            f = self.one(unit, s[1])
            return f and f"{{}} {s[0]} {f}"
        # (only a word before the name: where the name takes an ending the pattern alone is not enough)
        p = self.find("long", "compoundUnit[@type='per']/compoundUnitPattern")
        if not p or "/" in p or not p.startswith("{0} ") or not p.endswith(" {1}"):
            return None
        return p.replace("{1}", (self.chain[0] in ACCUSATIVE and self.one(unit, "accusative")) or name).replace("{0}", "{}")

    def symbols(self, unit):
        out = []
        for length in ("short", "narrow"):
            p = self.find(length, f"unit[@type='{unit}']/perUnitPattern")
            if p and p.replace(" ", "").startswith("{0}/"):
                out.append(p.split("/", 1)[1].strip())
            for e in (f"unit[@type='{unit}']/unitPattern[@count='one']", f"unit[@type='{unit}']/unitPattern[@count='other']"):
                if t := self.find(length, e):
                    out.append(t.replace("{0}", "").strip())
        out += [self.one(unit), self.one(unit, "accusative")]
        return [s for s in out if s and not re.search(r"[\d\s/,=;|]", s)]


def rows(cldr, code):
    loc = Locale(cldr, code)
    if not loc.chain:
        return []
    seen, out = set(), []

    def add(symbols, words, price):
        own = [s for s in dict.fromkeys(symbols) if s not in seen]
        seen.update(own)
        clean = lambda w: re.sub(r"\s+", " ", w[2:] if w.startswith("{}") else w).strip()
        words, price = clean(words).replace("pr. kg", "pr. kilogram").replace("pr. ", "per "), price and clean(price)
        if own and letters(words) > 2 - ("#" in words) and "²" not in words and words not in own:
            out.append((",".join(own), words, price if price and price != words else ""))

    base = {"es-la": "es", "pt-pt": "pt", "en-gb": "en", "en-au": "en", "nn": "nb"}.get(code, code)
    for r in filter(None, HAND.get(base, "").split(";")):
        symbols, _, words = r.partition("=")
        words, _, price = words.partition("|")
        if code == "pt-pt":
            words = words.replace("quilô", "quiló")
        # in place of the CLDR for these symbols; the names of the unit are added below
        out.append((symbols, words, price))
        seen.update(symbols.split(","))
    hand = {s: k for k, r in enumerate(out) for s in r[0].split(",")}
    how = PRICE.get(code)
    for symbols, unit, like in UNITS:
        p = loc.pattern(unit, like)
        syms = [s for s in symbols.split(",") if s]
        more = CYRILLIC if loc.chain[0] in CYR else ARABIC if code in ("ar",) else {}
        syms += [s for s in more.get(symbols, "").split(",") if s]
        syms += [s for s in loc.symbols(unit) if letters(s) > 1 or not unit.startswith(TIME) or s[-1] != "." and unit.split("-")[1] in ("hour", "second") and s not in ("t", "u") or not s.isascii() and s[-1] != "." and s.isalpha() and code in ("zh", "zh-tw", "yue", "ja", "ko") or (code, s) == ("fr", "j")]
        if (code, unit) == ("ar", "duration-quarter"):
            continue
        # the hand has this unit: only the other symbols of it are new
        k = next((hand[s] for s in syms if s in hand), None)
        if k is not None and symbols + unit:
            words, price = out[k][1], out[k][2]
            add(syms, words, price)
            continue
        if not p:
            continue
        price = None
        if how and (how[1] or not unit.startswith(TIME)) and (acc := loc.one(unit, "accusative") or loc.one(unit)):
            price = f"{how[0]} {acc}"
        add(syms, p, price)
    if "#" not in seen and (s := loc.split("mass-gram") or loc.split("mass-kilogram")) and s[0] and code not in ("et", "lv", "ka", "hy", "is", "sr"):
        add(["#"], f"{s[0]} #", f"{how[0]} #" if how else None)
    return out


CYR = {"ru", "uk", "be", "bg", "mk", "sr", "kk", "ky", "mn", "tt", "tg", "ba", "cv", "sah"}


def codes():
    own = {os.path.basename(f)[:-4] for f in glob.glob(f"{ROOT}/data/signs/*.tsv")} | {os.path.basename(f)[:-6] for f in glob.glob(f"{ROOT}/data/rules/*.rules")}
    own |= {"nb"}
    return sorted(c for c in own if c not in SKIP | {"no"} and not c.startswith(("ar-", "en-in", "es-la")))


def main():
    with open(f"{ROOT}/data/per.tsv", "w") as f:
        f.write("# What is said for the slash between an amount and the unit it is counted by (src/per.rs): language, symbols after the slash, words, words after money\n")
        f.write("# where they are others; `{}` is the amount where it is not said first, `#` a number and its unit (300 kcal/100 g).\n")
        f.write("# Written by tools/cldr_per.py from the Unicode CLDR, common/main (Unicode-3.0), and the words listed there.\n")
        n = 0
        for c in codes():
            for symbols, words, price in rows(sys.argv[1], c):
                f.write("\t".join([c, symbols, words] + ([price] if price else [])) + "\n")
                n += 1
        print(n)


if __name__ == "__main__":
    main()
