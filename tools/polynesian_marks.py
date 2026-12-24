"""Frequent words of Fijian and the Polynesian languages with the long vowels and glottal stops that plain typing leaves out (kakou > kākou): writes
the section [unmarked] and the header `marks` of the rule files. The words are used in a text without such marks only.

Lists, clones under --clones: github.com/lexibank/acd (Austronesian Comparative Dictionary) and github.com/lexibank/abvd (Austronesian Basic
Vocabulary Database), both CC BY 4.0, and for haw, mi and to github.com/unicode-org/cldr (common/main, common/annotations; Unicode License v3).
Kept: words whose sources agree on one marked form; from CLDR alone only what stands there three times. Two equal vowels are a long one, but not where a
hyphen of the source stands between them (whaka-atu). DROP: both readings are common words. ADD: grammatical words and names that the lists do not have;
a word cannot be in both.

usage: uv run tools/polynesian_marks.py --clones DIR [fj fud haw mi sm tkl to ty wls]
"""
import argparse
import collections
import csv
import html
import os
import re
import unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RULES = os.environ.get("POLYG2P_RULES", os.path.join(ROOT, "data", "rules"))
ACD = {"266": "fj", "607": "fud", "620": "haw", "330": "mi", "401": "sm", "1040": "ty", "1073": "tkl", "434": "to", "19662": "wls"}
ABVD = {"11": "fj", "210": "fud", "52": "haw", "85": "mi", "118": "sm", "173": "ty", "1636": "ty", "245": "tkl", "136": "to", "258": "wls"}
MARKS = "ʻʼ‘’'`ʔꞌ"
DROP = {
    "fj": "ka sa da ta to va ba se de ra koya mama vuna",
    "fud": "ke la ma pe se ta to ua",
    "haw": "ae aka eha ehu hiu hoai hue ie io kaua kekahi koe laiki lala lanai molokai nana nau nono nunu pea pio wahi",
    "mi": "aku ana anu kana kao ko mahara maku mana matu mau maui miti na peke rupe taku tana tara tau to wiwi",
    "sm": "ae afa ana aua fiafia iai ie ititi la lauititi lavalava lena lou maila nana nou oa pea po sui ta tamaititi to toe",
    "tkl": "he ko matua",
    "to": "ao aoaofia hai iki kati lai leo loloa mau otu pau pini tae uo vete",
    "ty": "ae ea horo hui ona papa tapu taua tea tia toe",
    "wls": "au ke ma ta to ua",
}
ADD = {
    "haw": "nā ʻaʻole ʻaʻohe kēlā kēnā poʻe hoʻi loaʻa iaʻu naʻe hoʻokahi ʻekahi ʻelua ʻekolu ʻelima ʻeono ʻehiku ʻewalu ʻeiwa ʻumi hawaiʻi oʻahu kauaʻi niʻihau kahoʻolawe",
    "mi": "tētahi ētahi ēnei ēnā ērā tēhea ēhea tōna ōna ōku tōku tōu nāku nōku mōku nāu nōu mōu nāna nōna mōna mō nō anō rānei kīhai kātahi rā ngāti ngāi māori whakatū whakatūranga",
    "to": "mālō",
    "ty": "hōʻē ʻaore ʻeiaha tāʻātoʻaraʻa",
}


def norm(w, lang):
    w = re.sub(f"[{MARKS}]", "ʻ", unicodedata.normalize("NFC", w.lower()))
    w = (w if lang == "fj" else w.replace("q", "ʻ")).replace("ŋ", "g" if lang in ("fj", "fud", "sm", "wls") else "ng")
    w = re.sub("([aeiou])[:ː]", lambda m: m[1] * 2, w)
    # Māori whaka- before a: the spelling with two letters (whakaaro) is read by the rules
    return re.sub(r"(?<!whak)([aeiou])\1" if lang == "mi" else r"([aeiou])\1", lambda m: unicodedata.normalize("NFC", m[1] + "\u0304"), w)


def plain(w):
    return re.sub("[\u0304ʻ]", "", unicodedata.normalize("NFD", w))


def table(clones, lang):
    n = collections.defaultdict(collections.Counter)

    def add(w, k):
        w = norm(w, lang)
        if re.fullmatch("((ng|wh|dr|[b-df-hj-np-tv-z]|ʻ)?[aeiouāēīōū])+", w):
            n[plain(w)][w] += k

    for src, ids in (("acd", ACD), ("abvd", ABVD)):
        with open(os.path.join(clones, src, "cldf", "forms.csv"), encoding="utf8") as f:
            for r in csv.DictReader(f):
                if ids.get(r["Language_ID"]) == lang:
                    for part in re.split("[,/;~]", re.sub(r"\(.*?\)|\[.*?\]", "", r["Value"])):
                        part = part.strip("*?. ")
                        if not re.search("^-|-$", part):
                            for w in part.split():
                                if not re.search(r"([aeiou])-\1", w.lower()):
                                    add(w.replace("-", ""), 3)
    for d in ("main", "annotations"):
        path = os.path.join(clones, "cldr", "common", d, lang + ".xml")
        if lang in ("haw", "mi", "to") and os.path.exists(path):
            with open(path, encoding="utf8") as f:
                text = re.sub(r"<(exemplarCharacters|parseLenient|cr|rbnf|characterLabel).*?</\1[^>]*>", "", f.read(), flags=re.S)
            for m in re.finditer(">([^<>]+)</", text):
                for w in re.findall(rf"[^\W\d_{MARKS}]+(?:[{MARKS}][^\W\d_{MARKS}]*)*|[{MARKS}][^\W\d_]+[^\s,()]*", html.unescape(m[1])):
                    add(w, 1)
    out = {}
    for p, k in n.items():
        w, c = k.most_common(1)[0]
        if w != p and len(p) > 1 and p[-1] in "aeiou" and c >= 3 and c >= 0.9 * sum(k.values()) and p not in DROP.get(lang, "").split():
            out[p] = w
    for w in ADD.get(lang, "").split():
        if plain(w) in DROP.get(lang, "").split():
            raise SystemExit(f"{lang} {w}: in ADD and in DROP")
        out[plain(w)] = w
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--clones", required=True)
    ap.add_argument("lang", nargs="*")
    a = ap.parse_args()
    for lang in a.lang or sorted(set(ACD.values())):
        path = os.path.join(RULES, lang + ".rules")
        with open(path, encoding="utf8") as f:
            text = f.read()
        sign = re.search("^apostrophe = (.)", text, re.M)[1]
        words = table(a.clones, lang)
        marks = "āēīōū"
        if any("ʻ" in w for w in words.values()):  # texts often have the glottal stop but no macron: each kind of mark counts for itself
            marks += " " + sign
            words.update({unicodedata.normalize("NFC", unicodedata.normalize("NFD", w).replace("\u0304", "")): w for w in list(words.values())})
        lines = [f"{p} > {w}".replace("ʻ", sign) for p, w in sorted(words.items()) if p != w]
        text = re.sub("^marks = .*\n", "", text, flags=re.M)
        text = re.sub("^(apostrophe = .*\n)", lambda m: f"{m[1]}marks = {marks}\n", text, flags=re.M)
        text = re.sub(r"\n\[unmarked\]\n.*?\n(?=\n\[)", "", text, flags=re.S)
        block = "\n[unmarked]\n// words typed without macron and glottal stop (tools/polynesian_marks.py)\n" + "\n".join(lines) + "\n"
        text = re.sub(r"\n(?=\n\[(?:pre|map)\]\n)", lambda m: "\n" + block.rstrip("\n") + "\n", text, count=1)
        with open(path, "w", encoding="utf8") as f:
            f.write(text)
        print(lang, len(lines))


if __name__ == "__main__":
    main()
