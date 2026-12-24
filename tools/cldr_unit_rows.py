"""Adds the units that a table of src/units lacks, with the names, plural forms and genders of the Unicode CLDR.

uv run tools/cldr_unit_rows.py CLDR_CHECKOUT          (a sparse checkout with common/main); prints the new rows
Also writes the genders of all these nouns to the end of data/num_gender.tsv, for the numerals before them (src/num_gender.rs, src/slavic_num.rs).

Source: common/main/<code>.xml, units, long names; three arrows stand for the short name. The forms of a row are in the order of the
`form` function of its table. HAND corrects or completes: the decibel, which the CLDR does not have, the tonne without `metric`, the
syllables of Vietnamese names as the table writes them, and the genitive plurals of hr sr bs (5 vata).
"""
import os
import re
import sys
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
UNITS = {
    "km": "length-kilometer", "cm": "length-centimeter", "mm": "length-millimeter", "kg": "mass-kilogram",
    "m": "length-meter", "l": "volume-liter", "dl": "volume-deciliter", "g": "mass-gram", "mg": "mass-milligram", "µg": "mass-microgram", "t": "mass-tonne", "ha": "area-hectare",
    "h": "duration-hour", "min": "duration-minute", "s": "duration-second", "ms": "duration-millisecond", "kWh": "energy-kilowatt-hour", "W": "power-watt", "kW": "power-kilowatt", "MW": "power-megawatt", "V": "electric-volt",
    "Hz": "frequency-hertz", "kHz": "frequency-kilohertz", "MHz": "frequency-megahertz", "GHz": "frequency-gigahertz", "kB": "digital-kilobyte", "MB": "digital-megabyte", "GB": "digital-gigabyte", "TB": "digital-terabyte",
    "kbit": "digital-kilobit", "Mbit": "digital-megabit", "Gbit": "digital-gigabit", "kJ": "energy-kilojoule", "kcal": "energy-kilocalorie", "bar": "pressure-bar", "mbar": "pressure-millibar", "hPa": "pressure-hectopascal", "dB": None,
}
# language: file, constant, the plural categories of its forms
SLAVIC = ["one", "few", "many", "other"]
TWO = ["one", "other"]
# the same unit in Cyrillic: a table that has it says the Latin symbol alike
SAME = {"km": "км", "cm": "см", "mm": "мм", "kg": "кг", "m": "м", "l": "л", "dl": "дл", "g": "г", "mg": "мг", "µg": "мкг", "t": "т", "ha": "га", "h": "ч год", "min": "мин хв", "s": "с", "kWh": "кВт·ч кВт·год", "W": "Вт", "kW": "кВт", "MW": "МВт", "V": "В", "Hz": "Гц", "kHz": "кГц", "MHz": "МГц",
        "GHz": "ГГц", "kB": "кБ", "MB": "МБ", "GB": "ГБ", "TB": "ТБ", "kJ": "кДж", "kcal": "ккал", "hPa": "гПа", "dB": "дБ"}
LANGS = {
    "en": ("germanic", "EN", TWO),
    "pt": ("romance", "PT", TWO), "es": ("romance", "ES", TWO), "it": ("romance", "IT", TWO), "fr": ("romance", "FR", TWO), "ca": ("romance", "CA", TWO), "ro": ("romance", "RO", ["one", "few", "other"]),
    "nl": ("germanic", "NL", TWO), "de": ("germanic", "DE", TWO), "sv": ("germanic", "SV", TWO), "da": ("germanic", "DA", TWO), "no": ("germanic", "NB", TWO), "af": ("germanic", "AF", TWO),
    "pl": ("slavic", "PL", ["one", "few", "many"]), "ru": ("slavic", "RU", ["one", "few", "many"]), "uk": ("slavic", "UK", SLAVIC), "be": ("slavic", "BE", SLAVIC), "cs": ("slavic", "CS", ["one", "few", "other", "many"]), "sk": ("slavic", "SK", ["one", "few", "other", "many"]),
    "sl": ("slavic", "SL", ["one", "two", "few", "other", "gen"]), "hr": ("slavic", "HR", ["one", "few", "other", "few"]), "bs": ("slavic", "BS", ["one", "few", "other", "few"]), "sr_Latn": ("slavic", "SR", ["one", "few", "other", "few"]), "bg": ("slavic", "BG", TWO), "mk": ("slavic", "MK", TWO),
    "hu": ("other", "HU", TWO), "el": ("other", "EL", TWO), "tr": ("other", "TR", TWO), "et": ("other", "ET", TWO), "lt": ("other", "LT", ["one", "few", "other", "many"]), "lv": ("other", "LV", ["one", "other", "zero"]),
    "id": ("asia_africa", "ID", ["other"]), "ms": ("asia_africa", "MS", ["other"]), "vi": ("asia_africa", "VI", ["other"]), "hi": ("asia_africa", "HI", TWO), "ko": ("asia_africa", "KO", ["other"]),
}
HAND = {
    "pt": "t=*uma tonelada,toneladas", "en": "t=tonne,tonnes", "es": "bar=bar,bares", "sv": "bar=bar,bar", "da": "t=ton,ton;bar=bar,bar", "no": "bar=bar,bar", "it": "bar=*un bar,bar;t=*una tonnellata,tonnellate", "nl": "t=ton,ton;bar=bar,bar", "ca": "t=tona,tones;dB=decibel,decibels", "af": "t=ton,ton;bar=bar,bar;dB=desibel,desibel", "ro": "t=tonă,tone,de tone;kB=kilobyte,kilobyți,de kilobyți",
    "uk": "t=тонна,тонни,тонн,тонни;dB=децибел,децибели,децибелів,децибела;bar=бар,бари,барів,бара;mbar=мілібар,мілібари,мілібарів,мілібара", "be": "t=тона,тоны,тон,тоны;bar=бар,бары,бараў,бара;kWh=кілават-гадзіна,кілават-гадзіны,кілават-гадзін,кілават-гадзіны",
    "ru": "t=тонна,тонны,тонн;bar=бар,бара,бар;W=ватт,ватта,ватт", "sl": "t=tona,toni,tone,ton,tone;ms=milisekunda,milisekundi,milisekunde,milisekund,milisekunde;kWh=kilovatna ura,kilovatni uri,kilovatne ure,kilovatnih ur,kilovatne ure",
    "hr": "kWh=kilovatsat,kilovatsata,kilovatsati,kilovatsata;W=vat,vata,vata,vata;V=volt,volta,volta,volta;ms=milisekunda,milisekunde,milisekundi,milisekunde",
    "bs": "t=tona,tone,tona,tone;kWh=kilovatsat,kilovatsata,kilovatsati,kilovatsata;W=vat,vata,vata,vata;V=volt,volta,volta,volta;Mbit/s=megabit u sekundi,megabita u sekundi,megabita u sekundi,megabita u sekundi",
    "bg": "t=тон,тона;bar=бар,бара", "hu": "t=tonna,tonna;dB=decibel,decibel", "lt": "t=tona,tonos,tonų,tonos", "lv": "t=tonna,tonnas,tonnu", "id": "t=ton;bar=bar", "ms": "t=tan;bar=bar",
    "vi": "t=tấn;dl=đề-xi-lít;µg=mi-crô-gam;ms=mi-li-giây;Hz=héc;kbit=ki-lô-bít;Mbit=mê-ga-bít;Gbit=gi-ga-bít;kHz=ki-lô-héc;MHz=mê-ga-héc;GHz=gi-ga-héc;kB=ki-lô-bai;MB=mê-ga-bai;GB=gi-ga-bai;TB=tê-ra-bai;kJ=ki-lô-jun;hPa=héc-tô-pát-can;mbar=mi-li-ba;bar=ba;dB=đề-xi-ben",
    "hi": "t=टन,टन;bar=बार,बार", "ko": "t=톤;h=시간;Mbit/s=초당 {} 메가비트;m/s=초당 {} 미터", "el": "dB=ντεσιμπέλ,ντεσιμπέλ",
}
# the word for one goes with the noun (`*` in src/units/mod.rs)
ONE = {"de": {"masculine": "ein", "neuter": "ein", "feminine": "eine"}, "it": {"masculine": "un", "feminine": "una"}, "fr": {"feminine": "une"}, "es": {"feminine": "una"}, "pt": {"feminine": "uma"}}
UP = "↑↑↑"
# where the CLDR gives no gender: nouns in these endings are feminine
FEMININE = {"be": ("а", "я"), "bg": ("а", "я"), "mk": "а"}
MARK = "# The units of src/units: Unicode CLDR, common/main, units, gender (tools/cldr_unit_rows.py)."


def genders(cldr):
    """rows `language, ^noun, class`: f feminine (ro: also the plural of a neuter noun, două grame), - other"""
    out = []
    for code in ("uk", "be", "cs", "sk", "sl", "bg", "mk", "ro", "lt", "lv", "sr"):
        file, const, order = LANGS["sr_Latn" if code == "sr" else code]
        s = open(f"{ROOT}/src/units/{file}.rs").read()
        i = s.index(f"const {const}: UnitLang")
        table = dict(re.findall(r'"([^"=]+)=([^"]*)"', s[i : s.index("\n    ],", i)]))
        root = ET.parse(f"{cldr}/common/main/{'hr' if code == 'sr' else code}.xml").getroot()
        for sym, unit in UNITS.items():
            forms = table.get(sym, "").split(",")
            if len(forms[0]) < 3 or not all(re.fullmatch(r"(de )?[^\W\d_]+", f) for f in forms):
                continue
            g = root.findtext(f"units/unitLength[@type='long']/unit[@type='{unit}']/gender")
            fem = forms[0].endswith(FEMININE[code]) if code in FEMININE else g == "feminine"
            # Croatian minuta, Serbian minut
            fem = forms[0].endswith("a") if code == "sr" else fem
            for k, f in enumerate(dict.fromkeys(forms)):
                f = f.removeprefix("de ")
                row = f"{code}\t^{f}\t{'f' if fem or code == 'ro' and k and g == 'neuter' else '-'}"
                if row not in out:
                    out.append(row)
            if code == "lv" and fem:
                out.append(f"lv\t^{forms[0][:-1]}{'u' if forms[0].endswith('a') else 'i'}\tf")
    p = f"{ROOT}/data/num_gender.tsv"
    s = open(p).read().split(MARK)[0]
    open(p, "w").write(s + MARK + "\n" + "\n".join(out) + "\n")
    print(len(out), "genders")


def main():
    for code, (file, const, order) in LANGS.items():
        root = ET.parse(f"{sys.argv[1]}/common/main/{code}.xml").getroot()
        path = f"{ROOT}/src/units/{file}.rs"
        s = open(path).read()
        i = s.index(f"const {const}: UnitLang")
        end = s.index("\n    ],", i)
        table = dict(re.findall(r'"([^"=]+)=([^"]*)"', s[i:end]))
        have = set(table)
        hand = dict(r.split("=", 1) for r in HAND.get(code, "").split(";") if r)
        cyrillic = code in ("ru", "uk", "be", "bg", "mk")
        rows = []

        def form(unit, count):
            for length in ("long", "short"):
                u = root.find(f"units/unitLength[@type='{length}']/unit[@type='{unit}']")
                for e in [] if u is None else u.findall("unitPattern"):
                    if e.get("count") == count and not e.get("case") and e.text != UP:
                        w = e.text.replace("\u00a0", " ").replace("{0}", "").strip()
                        # (a symbol is no word)
                        return w if length == "long" or len(w) > 2 and w.isalpha() and w.islower() and (not cyrillic or not w.isascii()) else None
            return None

        for sym in list(UNITS) + [x for x in hand if x not in UNITS]:
            if sym in have:
                continue
            own = next((table[x] for x in SAME.get(sym, "").split() if x in table), None) if cyrillic else None
            if own:
                rows.append(f"{sym}={own}")
                continue
            if sym in hand:
                rows.append(f"{sym}={hand[sym]}")
                continue
            unit = UNITS[sym]
            f = unit and [form(unit, "few" if c == "gen" else c) for c in order]
            if not f or None in f or any("/" in x or "," in x for x in f):
                print(code, sym, "no words", f)
                continue
            g = root.findtext(f"units/unitLength[@type='long']/unit[@type='{unit}']/gender")
            if code == "sl" and g != "feminine":
                f[4] = f[1]
            one = ONE.get(code, {}).get(g)
            if one:
                f[0] = f"*{one} {f[0]}"
            rows.append(f"{sym}={','.join(f if len(set(f)) > 1 or code in ('hu', 'tr') else f[:1] * min(len(f), 2) if len(f) < 3 else f)}")
        if rows:
            s = s[:end] + ("" if "(tools/cldr_unit_rows.py)" in s[i:end] else "\n        // (tools/cldr_unit_rows.py)") + "".join(f'\n        "{r}",' for r in rows) + s[end:]
            open(path, "w").write(s)
        print(code, "; ".join(rows))
    genders(sys.argv[1])


if __name__ == "__main__":
    main()
