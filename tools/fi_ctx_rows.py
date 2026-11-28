#!/usr/bin/env python3
"""Training rows for the Finnish boundary-gemination model (src/fi_ctx.rs, data/fi-ctx.g2p).

usage: fi_ctx_rows.py sentences.txt out.jsonl [--exclude eval_sentences.txt ...] [--limit N]
then:  train_ctx.py out.jsonl outdir --lang fi        (writes outdir/fi-ctx.g2p and fi-ctx-int8.g2p)

One sentence per line in. A morphological analyser (Stanza, Apache-2.0; its Finnish models are trained on UD
treebanks) gives the UD features of every word, which are mapped to the trigger classes of VISK § 34:
  connegative (Connegative=Yes, or the verb after a negative verb)            -> 1  (§ 109)
  A-infinitive (VerbForm=Inf, InfForm=1, no case)                             -> 1  (§ 120)
  2nd person singular imperative (Mood=Imp Person=2 Number=Sing, or a 2sg indicative without the final -t) -> 1  (§ 118)
  anything else                                                               -> 0
No cue word list is involved. Voikko (GPL) would do as the analyser; it is not needed. The sentences removed by
--exclude (exact after normalisation, and near-duplicates: token-set Jaccard >= 0.8) are the evaluation sentences.
Rows: {"t": encoder input, "p": [[offset, upos_id]], "h": [[offset, class, word]]}; the words in "h" are those
`target/release/fi_ctx_check` flags (the forms the model decides at run time).
"""
import argparse, collections, json, re, subprocess, sys, unicodedata, os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hetero_common import UPOS_ID  # noqa: E402

TOK = re.compile(r"[^\W\d_]+(?:[-'’][^\W\d_]+)*")
WORD = re.compile(r"^[^\W\d_]+(?:[-'’][^\W\d_]+)*$")


def norm(t):
    return " ".join(w.lower() for w in TOK.findall(unicodedata.normalize("NFC", t)))


def feats(f):
    return dict(kv.split("=") for kv in f.split("|") if "=" in kv)


def classify(ws, i):
    """ws = [(start, end, text, upos, feats)]; True when word i is a connegative, A-infinitive or 2sg imperative."""
    _, _, t, u, fs = ws[i]
    f = feats(fs)
    if f.get("Connegative") == "Yes":
        return True
    if f.get("VerbForm") == "Inf" and f.get("InfForm") == "1" and "Case" not in f:
        return True
    if f.get("Mood") == "Imp" and f.get("Person") == "2" and f.get("Number") == "Sing":
        return True
    if u in ("VERB", "AUX"):
        # the 2sg indicative always ends in -t, so a 2sg "indicative" without it is the imperative form (tule, jää)
        if f.get("VerbForm") == "Fin" and f.get("Mood") == "Ind" and f.get("Person") == "2" and f.get("Number") == "Sing" and not t.lower().endswith("t"):
            return True
        # the verb after a negative verb is the connegative (VISK § 109)
        if i > 0 and ws[i - 1][3] == "AUX" and feats(ws[i - 1][4]).get("Polarity") == "Neg":
            return True
    return False


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("sentences")
    ap.add_argument("out")
    ap.add_argument("--exclude", nargs="*", default=[])
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--check", default="target/release/fi_ctx_check")
    ap.add_argument("--stanza-dir", default=None)
    a = ap.parse_args()
    import stanza
    inv = collections.defaultdict(list)
    gold, gsets = set(), []
    for f in a.exclude:
        for l in open(f, encoding="utf8"):
            n = norm(l)
            if n and n not in gold:
                gold.add(n)
                gsets.append(frozenset(n.split()))
    for k, g in enumerate(gsets):
        for w in g:
            inv[w].append(k)

    def near(n):
        t = frozenset(n.split())
        cand = collections.Counter(k for w in t if len(inv.get(w, ())) < 40 for k in inv.get(w, ()))
        return any(c / len(t | gsets[k]) >= 0.8 for k, c in cand.items())

    texts, seen = [], set()
    for l in open(a.sentences, encoding="utf8"):
        t = unicodedata.normalize("NFC", l.strip())
        n = norm(t)
        if not n or n in seen or n in gold or len(n.split()) < 3 or len(t) > 300 or near(n):
            continue
        seen.add(n)
        texts.append(t)
        if a.limit and len(texts) >= a.limit:
            break
    print(len(texts), "sentences", file=sys.stderr)
    nlp = stanza.Pipeline("fi", processors="tokenize,mwt,pos,lemma", verbose=False, **({"dir": a.stanza_dir} if a.stanza_dir else {}))
    eng = subprocess.run([a.check], input="\n".join(texts) + "\n", capture_output=True, text=True).stdout.strip().split("\n")
    rows, st = [], collections.Counter()
    for i in range(0, len(texts), 128):
        chunk = texts[i : i + 128]
        for text, line, doc in zip(chunk, eng[i : i + 128], nlp.bulk_process([stanza.Document([], text=t) for t in chunk])):
            d = json.loads(line)
            ew = d["w"]
            ws = [(w.parent.start_char, w.parent.end_char, w.text, w.upos, w.feats or "") for s in doc.sentences for w in s.words]
            tw = [(j, text[w[0] : w[1]].lower()) for j, w in enumerate(ws) if w[3] != "PUNCT" and WORD.match(text[w[0] : w[1]])]
            p, h = [], []
            if [t for _, t in tw] == [w for _, w, _ in ew]:
                st["aligned"] += 1
                for (ti, _), (off, w, amb) in zip(tw, ew):
                    p.append([off, UPOS_ID.get(ws[ti][3], 17)])
                    if amb:
                        h.append([off, int(classify(ws, ti)), w])
            else:  # numerals etc. changed the word sequence: only words whose occurrences match one to one
                st["by occurrence"] += 1
                occ = collections.defaultdict(list)
                for ti, t in tw:
                    occ[t].append(ti)
                seen_w = collections.Counter()
                for off, w, amb in ew:
                    n = seen_w[w]
                    seen_w[w] += 1
                    if amb and len(occ[w]) == sum(1 for _, x, _ in ew if x == w):
                        h.append([off, int(classify(ws, occ[w][n])), w])
            if h:
                rows.append({"t": d["t"], "p": p, "h": h})
    print(dict(st), len(rows), "rows; classes", collections.Counter(k for r in rows for _, k, _ in r["h"]), file=sys.stderr)
    with open(a.out, "w", encoding="utf8") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
