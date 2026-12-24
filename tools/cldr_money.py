"""Writes data/money_names.tsv: the names of the currencies whose signs have letters (R$, A$, Kč) or that share the sign $, ¥ or kr.

uv run tools/cldr_money.py CLDR_CHECKOUT          (a sparse checkout with common/main)

Source: Unicode CLDR, common/main/<code>.xml, numbers/currencies: displayName with count, in the order of the plural categories of the
language that src/money_once.rs reads. A form that is not given is that of `other`, then the name without count. Drafts that nobody
confirmed are left out.
"""
import os
import sys
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CODES = "BRL CAD AUD NZD HKD SGD MXN ARS COP CLP PLN CZK HUF SEK NOK DKK ISK JPY CNY".split()
DRAFT = {"unconfirmed", "provisional"}
UP = "↑↑↑"
FOUR = "pl uk ru be cs sk lt"
ORDER = {c: "one few many other" for c in FOUR.split()} | {"sl": "one two few other", "hr": "one few other", "sr": "one few other", "bs": "one few other", "ro": "one few other",
    "lv": "zero one other", "ar": "zero one two few many other"}
LOCALE = {"nb": "no", "nn": "nn", "zh-tw": "zh_Hant", "pt-pt": "pt_PT"}
PARENT = {"nn": "no", "pt_PT": "pt"}
LANGS = ("af am ar az be bg bn bs ca cs da de el en es et eu fa fi fr gl gu hi hr hu hy id is it ja ka kk km kn ko ky lo lt lv mk ml mn mr ms my nb ne nl nn pa pl pt pt-pt ro ru si sk sl sq sr "
         "sv sw ta te th tr uk ur uz vi zh zh-tw zu").split()


def names(base, code, cur):
    f = os.path.join(base, f"{code}.xml")
    out = names(base, PARENT[code], cur) if code in PARENT else {}
    e = ET.parse(f).getroot().find(f"./numbers/currencies/currency[@type='{cur}']")
    for x in e.findall("displayName") if e is not None else []:
        if x.get("draft") not in DRAFT and x.text and x.text != UP and not x.get("alt"):
            out[x.get("count")] = x.text
    return out


def main(cldr):
    base = os.path.join(cldr, "common/main")
    rows = []
    for lang in LANGS:
        for cur in CODES:
            n = names(base, LOCALE.get(lang, lang), cur)
            last = n.get("other") or n.get(None)
            if not last or any(c in last for c in "()0123456789–"):
                continue
            forms = [n.get(c) or last for c in ORDER.get(lang, "one other").split()]
            if lang in ("ja", "zh", "zh-tw"):
                forms = [f.replace(" ", "") for f in forms]
            rows.append(f"{lang}\t{cur}\t{forms[0] if len(set(forms)) == 1 else '|'.join(forms)}\n")
    head = ("# Names of currencies (src/money_once.rs): language, code (ISO 4217), forms in the order of the plural categories; one form where all are alike.\n"
            "# Written by tools/cldr_money.py from the Unicode CLDR, common/main (currencies, displayName with count), Unicode-3.0.\n")
    with open(os.path.join(ROOT, "data/money_names.tsv"), "w", encoding="utf-8") as f:
        f.write(head + "".join(rows))


main(sys.argv[1])
