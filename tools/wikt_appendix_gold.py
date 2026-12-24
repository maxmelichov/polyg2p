"""Word lists with the IPA of English Wiktionary for the languages whose entries are appendix pages (Klingon, Quenya, Lojban, ...), which
the kaikki.org extract and WikiPron leave out. Evaluation only (CC BY-SA): the lists stay outside the repository.

usage: uv run tools/wikt_appendix_gold.py [--out sources] [--cache DIR] CODE=NAME ...
       e.g. jbo=Lojban lfn="Lingua Franca Nova" qya=Quenya sjn=Sindarin tlh=Klingon tok="Toki Pona" nov=Novial
Reads the members of `Category:NAME terms with IPA pronunciation`, 50 pages a request, and waits as long as the server asks.
"""
import argparse
import html
import json
import os
import re
import time
import urllib.error
import urllib.parse
import urllib.request


def api(**p):
    u = "https://en.wiktionary.org/w/api.php?" + urllib.parse.urlencode(dict({"format": "json", "action": "query", "maxlag": 5}, **p))
    for _ in range(8):
        try:
            time.sleep(1.5)
            with urllib.request.urlopen(urllib.request.Request(u, headers={"User-Agent": "g2p-eval/1.0"}), timeout=60) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            time.sleep(int(e.headers.get("Retry-After") or 30))
    raise SystemExit("no answer from en.wiktionary.org")


def pages(name):
    titles, more = [], {}
    while True:
        r = api(list="categorymembers", cmtitle=f"Category:{name} terms with IPA pronunciation", cmlimit=500, **more)
        titles += [m["title"] for m in r["query"]["categorymembers"]]
        if "continue" not in r:
            break
        more = {"cmcontinue": r["continue"]["cmcontinue"]}
    out = {}
    for i in range(0, len(titles), 50):
        r = api(prop="revisions", rvprop="content", rvslots="main", titles="|".join(titles[i : i + 50]))
        out.update({p["title"]: p["revisions"][0]["slots"]["main"]["*"] for p in r["query"]["pages"].values() if "revisions" in p})
    return out


def render(title, template):
    """The IPA of a template that makes it from the title of the page."""
    h = api(action="parse", title=title, text=template, prop="text", contentmodel="wikitext")["parse"]["text"]["*"]
    return [html.unescape(re.sub("<[^>]+>", "", x)) for x in re.findall(r'<span class="IPA[^"]*">(.*?)</span>', h)]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("lang", nargs="+")
    ap.add_argument("--out", default="sources")
    ap.add_argument("--cache", default="sources/wikt")
    a = ap.parse_args()
    os.makedirs(a.cache, exist_ok=True)
    for x in a.lang:
        code, name = x.split("=", 1)
        f = os.path.join(a.cache, code + ".json")
        if not os.path.exists(f):
            d = pages(name)
            with open(f, "w", encoding="utf8") as h:
                json.dump(d, h, ensure_ascii=False)
        with open(f, encoding="utf8") as h:
            d = json.load(h)
        rows, new = [], False
        for t, txt in sorted(d.items()):
            w = t.split("/")[-1] if t.startswith(("Appendix:", "Reconstruction:")) else t
            made = re.findall(r"\{\{%s-(?:IPA|pron|pronunciation)[^{}]*\}\}" % re.escape(code), txt)
            if made and "\0" not in txt:
                d[t] = txt = txt + "\0" + "\0".join(render(t, made[0]))
                new = True
            rows += [f"{w}\t{p}\n" for p in txt.split("\0")[1:] if re.fullmatch(r"[/\[].+[/\]]", p)]
            for m in re.findall(r"\{\{IPA\|%s\|([^{}]*)\}\}" % re.escape(code), txt.split("\0")[0]):
                for p in m.split("|"):
                    if re.fullmatch(r"\s*[/\[].+[/\]]\s*", p):
                        rows.append(f"{w}\t{p.strip()}\n")
        if new:
            with open(f, "w", encoding="utf8") as h:
                json.dump(d, h, ensure_ascii=False)
        out = os.path.join(a.out, f"wikt_{code}.tsv")
        with open(out, "w", encoding="utf8") as h:
            h.writelines(dict.fromkeys(rows))
        print(out, len(rows))


if __name__ == "__main__":
    main()
