"""data/counted_nouns.tsv: the gender of the nouns that the Unicode CLDR counts (hours, days, metres, bytes ...), for the numerals that agree with them
(src/counted.rs).

usage: uv run tools/counted_nouns.py CLDR/common/main > data/counted_nouns.tsv
"""
import sys
import unicodedata
import xml.etree.ElementTree as ET

LANGS = "da sv nb de it ca fr el cs sk sl ro pt es hr sr lt uk ru pl".split()
# no genders, but 1 has another form before a noun: gender u
PLAIN = "ta te ml".split()
SHORT = {"masculine": "m", "inanimate": "m", "feminine": "f", "neuter": "n", "common": "c"}

print("# Gender of counted nouns, from the unit patterns of the Unicode CLDR (common/main, long forms; Unicode-3.0). tools/counted_nouns.py.")
for lang in LANGS + PLAIN:
    root = ET.parse(f"{sys.argv[1]}/{'no' if lang == 'nb' else lang}.xml").getroot()
    by = {}
    for unit in root.findall(".//unitLength[@type='long']/unit"):
        gender = "u" if lang in PLAIN else SHORT.get(unit.findtext("gender"))
        if not gender or "-per-" in unit.get("type") or unit.get("type").startswith("concentr"):
            continue
        patterns = unit.findall("unitPattern")
        # ↑↑↑: as in the short form
        if any(p.text == "↑↑↑" for p in patterns):
            patterns += root.findall(f".//unitLength[@type='short']/unit[@type='{unit.get('type')}']/unitPattern")
        for p in patterns:
            if p.get("case") not in (None, "accusative"):
                continue
            words = (p.text or "").replace("{0}", " ").split()
            # one word: with an adjective or a genitive it is not clear which word is the noun
            if len(words) == 1 and all(c.isalpha() or c == "-" or unicodedata.category(c) in ("Mn", "Mc") for c in words[0]):
                by.setdefault(words[0], set()).add(gender)
    for gender in "mfncu":
        nouns = sorted(w for w, g in by.items() if g == {gender})
        if nouns:
            print(lang, gender, " ".join(nouns), sep="\t")
