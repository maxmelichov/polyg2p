"""Sets `thousands = ,` in data/rules/*.rules and writes docs/number-separators.md.

uv run tools/number_separators.py CLDR_CHECKOUT          (a sparse checkout with common/main, common/supplemental, common/properties)

What decides, in this order:
1. DEAD: languages without speakers, reconstructed ones and Church Latin get the comma.
2. CLDR has the number symbols of the language: its own file states them, or it is one of the locales CLDR has checked
   (coverageLevels.txt) and it keeps the root values.
3. The CLDR locale of the country (likelySubtags.xml gives the country), in the language that is written most there.
4. INVENTED: constructed languages without a country.
A file whose decimal sign is a point takes 1,250 as a thousand (`thousands = ,`), one whose decimal sign is a comma does not.
"""
import functools
import glob
import os
import re
import sys
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEAD = """ae akk ang arc cel-pro bnt-pro cmg cop dlm dum ecy egy emy enm ett fro gem-pro gez gmh gml gmq-pro gmy goh got grc grc-byz
grc-koine grc-koine4 hit ine-pro itc-ola kaw la-eccl map-pro nci non non-runr ofs ojp okm orv osc osp osx pal peo pgd pox poz-pro
sem-pro sga mga sla-pro wlm sog sux syc tpw trk-pro txb uby urj-fin-pro urj-pro xbc xcl xlc xld xlu xtg xto xum zlw-opl""".split()
# constructed languages: the locale whose writing their grammars and texts follow
INVENTED = {"io": "eo", "nov": "eo", "vo": "eo", "lfn": "eo", "jbo": "en", "tlh": "en", "qya": "en", "sjn": "en", "art-x-navi": "en", "avk": "fr", "isv": "pl"}
# languages CLDR has under another code
LOCALE = {"prs": "fa_AF", "lmp": "en_CM"}
# languages for which likelySubtags.xml has no country
REGION = {"mnk": "SN", "bcc": "PK", "con-new": "EC", "con-old": "EC", "cul": "PE", "lbk": "PH", "mup": "IN", "quh": "BO", "spy": "KE", "ttq": "NE", "wlc": "KM", "bxk": "KE", "hea": "CN", "emk": "GN", "jii": "SO", "nmy": "CN", "sjs": "MA", "zyb": "CN", "rmy": "RO", "pbu": "AF", "mvi": "JP", "rys": "JP", "xug": "JP", "yoi": "JP", "ryu": "JP", "ain": "JP", "wuu": "CN"}
# the language most text of a country is written in, for the countries the rule files need
COUNTRY = {
    "TD": "fr_TD", "CG": "fr_CG", "CF": "fr_CF", "PA": "es_PA", "CR": "es_CR", "SK": "sk", "BW": "en_BW",
    "RU": "ru", "UA": "uk", "GE": "ka", "AZ": "az", "MD": "ro_MD", "RO": "ro", "RS": "sr", "PL": "pl", "LV": "lv", "LT": "lt", "HR": "hr",
    "TR": "tr", "NL": "nl", "BE": "fr_BE", "DE": "de", "SE": "sv", "NO": "nb", "FI": "fi", "IT": "it", "FR": "fr", "ES": "es", "GB": "en_GB",
    "US": "en_US", "CA": "en_CA", "GU": "en_GU", "MX": "es_MX", "HN": "es_HN", "NI": "es_NI", "SV": "es_SV", "GT": "es_GT", "PE": "es_PE",
    "EC": "es_EC", "CO": "es_CO", "BO": "es_BO", "VE": "es_VE", "CL": "es_CL", "BR": "pt_BR", "CW": "nl_CW",
    "PH": "en_PH", "ID": "id", "MY": "ms", "TL": "pt_TL", "MM": "my", "CN": "zh", "TW": "zh_Hant", "IN": "en_IN", "NP": "ne", "BD": "bn", "BT": "en_BT",
    "MV": "en_MV", "IR": "fa", "IQ": "ar_IQ", "IL": "he", "ET": "am", "ER": "ti", "UG": "en_UG", "MW": "en_MW", "NG": "en_NG", "SL": "en_SL",
    "BJ": "fr_BJ", "BF": "fr_BF", "ML": "fr_ML", "MG": "fr_MG", "MU": "en_MU", "FJ": "en_FJ", "KI": "en_KI", "NU": "en_NU", "FM": "en_FM",
    "GH": "en_GH", "ZM": "en_ZM", "ZW": "en_ZW", "KE": "en_KE", "TZ": "en_TZ", "SS": "en_SS", "LR": "en_LR", "NA": "en_NA", "ZA": "en_ZA", "SD": "ar_SD",
    "SO": "so", "DZ": "fr_DZ", "MA": "fr_MA", "SN": "fr_SN", "GN": "fr_GN", "CI": "fr_CI", "TG": "fr_TG", "NE": "fr_NE", "CM": "fr_CM", "CD": "fr_CD",
    "KM": "fr_KM", "YT": "fr_YT", "SC": "fr_SC", "GQ": "es_GQ", "AO": "pt_AO", "MZ": "pt_MZ", "ST": "pt_ST", "GW": "pt_GW", "PT": "pt_PT", "IM": "en_IM",
    "JE": "en_JE", "AT": "de_AT", "CH": "de_CH", "XK": "sq_XK", "GR": "el", "EE": "et", "KG": "ky", "KR": "ko", "PK": "en_PK", "TH": "th", "VN": "vi",
    "BN": "ms_BN", "AU": "en_AU", "PG": "en_PG", "SB": "en_SB", "VU": "en_VU", "MH": "en_MH", "LC": "en_LC", "JM": "en_JM", "GF": "fr_GF", "GP": "fr_GP", "SR": "nl_SR",
    "BZ": "en_BZ", "WF": "fr_WF", "LA": "lo", "GA": "fr_GA", "RE": "fr_RE", "AF": "ps",
    "TJ": "tg", "PY": "es_PY", "AR": "es_AR", "JP": "ja",
    "PW": "en_PW", "CK": "en_CK", "TK": "en_TK", "TV": "en_TV", "WS": "en_WS", "TO": "en_TO", "PF": "fr_PF",
}
SPACE = {"٫": "momayyez", "٬": "Arabic comma", "\xa0": "space", " ": "space", "'": "apostrophe", "’": "apostrophe", ".": "point", ",": "comma"}


def main():
    cldr = os.path.join(sys.argv[1], "common")
    have = {os.path.basename(f)[:-4] for f in glob.glob(f"{cldr}/main/*.xml")}
    parent = {}
    for p in ET.parse(f"{cldr}/supplemental/supplementalData.xml").getroot().iter("parentLocales"):
        if not p.get("component"):
            parent.update({l: x.get("parent") for x in p.findall("parentLocale") for l in (x.get("locales") or "").split()})
    likely = {x.get("from"): x.get("to") for x in ET.parse(f"{cldr}/supplemental/likelySubtags.xml").getroot().iter("likelySubtag")}
    checked = set(re.findall(r"^(\w+) *;", open(f"{cldr}/properties/coverageLevels.txt").read(), re.M))

    @functools.cache
    def stated(loc, tag):
        s = ET.parse(f"{cldr}/main/{loc}.xml").getroot().find(f"numbers/symbols[@numberSystem='latn']/{tag}")
        return s.text if s is not None and s.text != "↑↑↑" else None

    def symbol(loc, tag):
        while loc and loc != "root":
            if loc in have and (v := stated(loc, tag)):
                return v
            loc = parent.get(loc) or "_".join(loc.split("_")[:-1])
        return {"decimal": ".", "group": ","}[tag]

    text, header = {}, {}
    for f in sorted(glob.glob(f"{ROOT}/data/rules/*.rules")):
        code = os.path.basename(f)[:-6]
        text[code] = open(f).read()
        head = re.split(r"^\[", text[code], maxsplit=1, flags=re.M)[0]
        header[code] = dict(re.findall(r"^(\w+) = (.*?)(?:\s+//.*)?$", head, re.M))

    rows, comma = [], {}
    for code, h in header.items():
        if "spelling_of" in h:
            continue
        base = h.get("include", code) if "-" in code else code
        names = [code.replace("-", "_").split("_")[0] if "-" in code and code not in have else code, base, *h.get("alias", "").split()]
        own = LOCALE.get(code) or next((n for n in names if n in have and (stated(n, "decimal") or n in checked)), None)
        region = REGION.get(code) or next((likely[n].split("_")[-1] for n in names if n in likely), "")
        if code in DEAD:
            comma[code], why = True, "no longer spoken"
        elif own:
            comma[code], why = symbol(own, "decimal") == ".", f"CLDR `{own}`"
        elif code in INVENTED or region in COUNTRY:
            loc = INVENTED.get(code) or COUNTRY[region]
            comma[code], why = symbol(loc, "decimal") == ".", f"{'as' if code in INVENTED else region + ':'} CLDR `{loc}`"
            own = loc
        else:
            sys.exit(f"{code}: no source ({names}, {region})")
        signs = "" if code in DEAD else f"{SPACE.get(symbol(own, 'group'), symbol(own, 'group'))} / {SPACE[symbol(own, 'decimal')]}"
        rows.append((code, h.get("name", ""), "comma" if comma[code] else "point", why, signs))

    for code, h in header.items():
        if code not in comma:
            continue
        # an included file hands its header on
        want = "," if comma[code] else "." if comma.get(h.get("include")) or h.get("thousands") == "." else None
        t = re.sub(r"^thousands = .*\n", "", text[code], flags=re.M)
        if want:
            at = re.search(r"^decimal = .*\n", t, re.M) or re.search(r"^script = .*\n", t, re.M) or re.search(r"^name = .*\n", t, re.M)
            t = f"{t[:at.end()]}thousands = {want}\n{t[at.end():]}"
        if sorted(t.split("\n")) != sorted(text[code].split("\n")):
            open(f"{ROOT}/data/rules/{code}.rules", "w").write(t)

    n = sum(comma.values())
    out = [
        "# Thousands and decimal signs of the rule files", "",
        "Written by `tools/number_separators.py`; do not edit by hand.", "",
        "A number with two or more separators of one kind between groups of three (1,250,000 or 1.250.000) is a whole number in every",
        "language. A single one follows the convention of the file: where the thousands sign is the comma (`thousands = ,` in the header)",
        "1,250 is a thousand two hundred and fifty and 1.250 a decimal; where it is the point it is the other way round. 1,5 and 1.5 are",
        "decimals everywhere.", "",
        f"{n} files take the comma, {len(comma) - n} the point (or a space). Source: the number symbols of the Unicode CLDR (decimal sign point: comma",
        "file). Where CLDR has no data for the language it is the CLDR locale of its country, in the language most text is written in",
        "there; a language that is no longer spoken takes the comma. The last column has the thousands and the decimal sign of the CLDR",
        "locale. A second script of a language (`spelling_of`) is read by that language and is not listed.", "",
        "| code | language | thousands | why | CLDR signs |", "|---|---|---|---|---|",
        *(f"| {' | '.join(r)} |" for r in rows), "",
    ]
    open(f"{ROOT}/docs/number-separators.md", "w").write("\n".join(out))
    print(n, "comma,", len(comma) - n, "point")


main()
