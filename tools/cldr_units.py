"""Adds a [units] section to the files of data/rules that have none, with the words of the Unicode CLDR.

uv run tools/cldr_units.py CLDR_CHECKOUT          (a sparse checkout with common/main)

Source: common/main/<code>.xml, units/unitLength type="long", the patterns after 1 and after any other number. A pattern
that inherits (three arrows) takes the pattern after other numbers, then the display name, the short pattern where that is a
word (fa ur), then the parent locale. Drafts
that nobody confirmed are left out, and so are languages the CLDR has no words for.
"""
import glob
import os
import re
import sys
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
UNITS = {
    "km": "length-kilometer", "m": "length-meter", "cm": "length-centimeter", "mm": "length-millimeter", "kg": "mass-kilogram", "g": "mass-gram",
    "mg": "mass-milligram", "l": "volume-liter", "ml": "volume-milliliter", "m²": "area-square-meter", "km²": "area-square-kilometer",
    "km/h": "speed-kilometer-per-hour", "°C": "temperature-celsius",
}
PARENT = {"nn": "no"}
DRAFT = {"unconfirmed", "provisional"}


def units(cldr, loc, length):
    p = f"{cldr}/common/main/{loc}.xml"
    u = ET.parse(p).getroot().find(f"units/unitLength[@type='{length}']") if os.path.exists(p) else None
    return {} if u is None else {x.get("type"): x for x in u.findall("unit")}


def text(e):
    return e.text if e is not None and e.text and e.text != "↑↑↑" and e.get("draft") not in DRAFT else None


def pattern(unit, count):
    return text(next((q for q in unit.findall("unitPattern") if q.get("count") == count and not q.get("case")), None))


def forms(unit):
    """(after 1, after other numbers, is the unit said first)"""
    other = pattern(unit, "other")
    if other is None and (name := text(unit.find("displayName"))):
        other = "{0} " + name
    if other is None or "{0}" not in other:
        return None
    one = pattern(unit, "one") or other
    first = not other.startswith("{0}")
    clean = lambda s: re.sub(r"\s+", " ", s.replace("{0}", " ")).strip()
    return clean(one), clean(other), first


def letters(s):
    return sum(c.isalpha() for c in s)


def main():
    cldr = sys.argv[1]
    for f in sorted(glob.glob(f"{ROOT}/data/rules/*.rules")):
        code, s = os.path.basename(f)[:-6], open(f).read()
        if "\n[units]" in s or re.search(r"^spelling_of", s, re.M):
            continue
        lines, first = {}, set()
        for loc in [code.replace("-", "_"), PARENT.get(code)]:
            long, short = units(cldr, loc, "long"), units(cldr, loc, "short")
            for sym, kind in UNITS.items():
                if sym in lines or kind not in long:
                    continue
                w = forms(long[kind]) or (kind in short and forms(short[kind]))
                if not w:
                    continue
                one, other, unit_first = w
                # the symbol itself is not a word
                if other.lower() in (sym.lower(), "") or letters(other) < 3 or "," in one + other or "=" in one + other:
                    continue
                first.add(unit_first)
                lines[sym] = other if one == other else f"{one}, {other}"
                # how the language writes the symbol (км)
                own = kind in short and pattern(short[kind], "other")
                own = own and own.replace("{0}", "").strip()
                if own and own not in (sym, one, other) and re.fullmatch(r"[^\W\d_]{1,3}[²]?(/[^\W\d_]{1,2})?", own) and not own.isascii():
                    lines[own] = lines[sym]
        if not lines or len(first) > 1:
            print(code, "no words" if not lines else "mixed order")
            continue
        block = "\n[units]\n// words: Unicode CLDR, common/main (Unicode-3.0)\n" + "".join(f"{k} = {v}\n" for k, v in lines.items())
        if first == {True}:
            s = re.sub(r"^(name = .*\n)", r"\1unit_first = yes\n", s, count=1, flags=re.M)
        open(f, "w").write(s.rstrip("\n") + "\n" + block)
        print(code, len(lines), lines.get("km"), "|", lines.get("kg"), "| unit first" if first == {True} else "")


if __name__ == "__main__":
    main()
