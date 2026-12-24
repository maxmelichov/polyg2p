# /// script
# requires-python = ">=3.9"
# ///
"""Build data/dates.txt: how a date written in digits (3.11.2024, 3/11/2024, 2024-11-03) is written out, one language per line:
the code, a pattern with {d} the day, {m} the month name, {n} the month in digits, {y} the year, and the twelve month names.

Source: Unicode CLDR, common/main (Unicode License v3): the names of the months in dates (format, wide) and the order of the
long date pattern. The words in ORDER are the author's: they are the ones said in such a date (tl ika-3 ng Nobyembre).

usage: uv run tools/cldr_dates.py CLDR_CHECKOUT > data/dates.txt
"""
import glob
import os
import re
import sys
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# built-in languages; those with dates of their own get the shape that they read
BUILTIN = "ca am ti sw ha zu xh af rw sn om hi mr ne bn pa gu ta te kn ml si mn eo tl az uz hy ka my km th lo".split()
SAME = {
    "{d}.{n}.{y}": "ru uk be pl cs sk sl hr sr bs bg mk lv et lb kk fi de".split(),
    "{y}-{n}-{d}": ["hu"],
    "{y}년 {n}월 {d}일": ["ko"],
    "{y}年{n}月{d}日": ["ja"],
    "ngày {d} tháng {n} năm {y}": ["vi"],
    "{d}/{n}/{y}": ["ms"],
    "{y} m. {m} {d} d.": ["lt"],
}
ORDER = {
    "eo": "la {d}-a de {m} {y}", "tl": "ika-{d} ng {m} {y}", "uz": "{y}-yil {d}-{m}", "hy": "{y} թվականի {m} {d}-ին", "mn": "{y} оны {m}ын {d}",
    "my": "{y} ခုနှစ် {m}လ {d} ရက်", "km": "ថ្ងៃទី {d} ខែ {m} ឆ្នាំ {y}", "ky": "{y}-жыл {d}-{m}", "tt": "{d} {m} {y} ел", "ba": "{d} {m} {y} йыл",
    "am": "{m} {d} ቀን {y}", "kn": "{m} {d} {y}", "ml": "{y} {m} {d}", "ne": "{y} {m} {d}", "si": "{y} {m} {d}", "ti": "{m} {d} {y}", "sw": "tarehe {d} {m} {y}",
    "eu": "{y}ko {m}ren {d}a", "is": "{d}. {m} {y}", "nn": "{d}. {m} {y}", "ku": "{d} {m}a {y}", "gd": "{d} {m} {y}", "ckb": "{d} {m} {y}", "mt": "{d} ta' {m} {y}",
}
# month names that CLDR lacks or gives for another calendar
# (ps: CLDR has another word for May; ps.wikipedia: مې)
MONTHS = {"ps": "جنوري فبروري مارچ اپریل مې جون جولای اګست سېپتمبر اکتوبر نومبر دسمبر", "si": "ජනවාරි පෙබරවාරි මාර්තු අප්‍රේල් මැයි ජූනි ජූලි අගෝස්තු සැප්තැම්බර් ඔක්තෝබර් නොවැම්බර් දෙසැම්බර්".split()}
FILE = {"tl": "fil"}
DROP = set("cic cop osa tok lkt kgp kk-arab bo dz ln os st nso ts tn ty".split())


def names_and_pattern(cldr, code):
    p = f"{cldr}/common/main/{FILE.get(code, code).replace('-', '_')}.xml"
    g = ET.parse(p).getroot().find("dates/calendars/calendar[@type='gregorian']") if os.path.exists(p) else None
    if g is None:
        return None, None
    text = lambda e: None if e is None or not e.text or "↑" in e.text or e.get("draft") in ("unconfirmed", "provisional") else e.text
    names = None
    for ctx in ("format", "stand-alone"):
        w = g.find(f"months/monthContext[@type='{ctx}']/monthWidth[@type='wide']")
        v = [text(next((m for m in w.findall("month") if m.get("type") == str(k) and m.get("yeartype") is None), None)) for k in range(1, 13)] if w is not None else [None]
        if all(v):
            names = v
            break
    return names, text(g.find("dateFormats/dateFormatLength[@type='long']/dateFormat/pattern"))


def main():
    out = {c: (pat, []) for pat, codes in SAME.items() for c in codes}
    codes = BUILTIN + ["lt"] + sorted(os.path.basename(f)[:-6] for f in glob.glob(f"{ROOT}/data/rules/*.rules"))
    for c in codes:
        names, pat = names_and_pattern(sys.argv[1], c)
        names = MONTHS.get(c, names)
        if not names or c in DROP:
            continue
        if c in ORDER or c in out:
            pat = ORDER.get(c) or out[c][0]
        elif pat and not re.match(r"MMMM d", pat) or c == "ceb":
            pat = re.sub(r"'([^']*)'", lambda m: m[1].replace("d", "\0").replace("y", "\1").replace("M", "\2"), pat)
            pat = re.sub(r"\bG\b|[,،]", " ", pat)
            pat = re.sub(r"d+", "{d}", re.sub(r"M+", "{m}", re.sub(r"y+", "{y}", pat)))
            pat = pat.replace("\0", "d").replace("\1", "y").replace("\2", "M").replace("{d}.", "{d}")
        else:
            pat = "{d} {m} {y}"
        # (written with a capital only at the head of a heading: eo Novembro)
        names = [n.lower() if c in ("eo", "tyv") else n.replace("‌", "") for n in names]
        out[c] = (re.sub(r"\s+", " ", pat).strip(), names)
    print("// dates written in digits; from the Unicode CLDR, common/main (Unicode License v3), by tools/cldr_dates.py")
    for c in sorted(out):
        print(c, out[c][0], "|".join(out[c][1]), sep="\t")


if __name__ == "__main__":
    main()
