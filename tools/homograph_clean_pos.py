"""Part-of-speech tag of the marked word of every pooled sentence (spaCy en_core_web_sm, MIT; CPU).

usage: homograph_clean_pos.py IN.jsonl OUT.tsv [--procs N]
OUT: one line per input line, `tag<TAB>dep<TAB>head lemma<TAB>head tag` of the marked word, '-' when it is not a token of its own.
Needs spaCy 3.7 and the en_core_web_sm package.
"""
import json, sys, time
import spacy

nlp = spacy.load("en_core_web_sm", disable=["ner", "lemmatizer", "attribute_ruler", "senter"])
procs = int(sys.argv[sys.argv.index("--procs") + 1]) if "--procs" in sys.argv else 1


def recs():
    for l in open(sys.argv[1], encoding="utf8"):
        r = json.loads(l)
        yield r["s"], len(r["s"].encode()[: r["a"]].decode())


if __name__ == "__main__":
    t0 = time.time()
    with open(sys.argv[2], "w") as f:
        for n, (doc, a) in enumerate(nlp.pipe(recs(), as_tuples=True, batch_size=256, n_process=procs)):
            o = "-"
            for t in doc:
                if t.idx <= a < t.idx + len(t):
                    o = f"{t.tag_}\t{t.dep_}\t{t.head.lower_}\t{t.head.tag_}"
                    break
            f.write(o + "\n")
            if n % 50000 == 0:
                print(n, f"{time.time() - t0:.0f}s", flush=True)
