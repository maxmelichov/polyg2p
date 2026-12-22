"""Reading labels for the words whose readings share a part of speech (bass, lead, row, tear, read ...): a masked language model
(distilroberta-base, Apache-2.0) scores author-written substitutes of each reading in the word's place, and the reading whose substitutes fit best wins.

usage: homograph_clean_sense.py IN.jsonl POS.tsv OUT.tsv [--max N] [--words a,b]     OUT: `line number<TAB>reading<TAB>margin` (log ratio), one per scored line
"""
import collections, json, math, os, random, sys, time
import torch
from transformers import AutoModelForMaskedLM, AutoTokenizer

# word -> tags to score (None: all) -> reading -> substitutes; written for this script
SUBS = {
    "august": (None, {"month": "July June September October March April", "name": "William Henry Friedrich Karl Robert", "adj": "noble distinguished venerable prestigious great"}),
    "axes": (None, {"ax": "knives swords hammers tools weapons spears saws", "axis": "lines dimensions planes directions coordinates angles variables"}),
    "bass": (None, {"music": "guitar drums piano vocals keyboard rhythm voice sound", "fish": "fish trout salmon carp perch pike cod"}),
    "bologna": (None, {"city": "Milan Rome Florence Paris Venice Italy", "sausage": "ham sausage cheese bacon salami turkey nonsense"}),
    "bow": ("N", {"knot": "ribbon arrow knot rifle sword scarf spear violin", "bend": "stern deck side nod smile front rear wave"}),
    "bows": ("N", {"knot": "ribbons arrows knots rifles swords scarves spears", "bend": "decks sides nods smiles waves prayers"}),
    "celtic": (None, {"sport": "Rangers Arsenal Liverpool Chelsea Aberdeen Lakers", "culture": "Irish Scottish Welsh Roman ancient Germanic Norse"}),
    "jesus": (None, {"spanish": "Jose Juan Carlos Miguel Pedro Luis", "name": "Christ God Moses Paul Buddha Mary"}),
    "job": (None, {"bible": "Moses David Isaiah Jonah Abraham Noah", "work": "work position career role task post duty"}),
    "lead": ("N", {"metal": "iron copper zinc mercury steel metal arsenic", "verb": "advantage role edge leadership clue head guide star"}),
    "leads": ("N", {"metal": "irons metals pencils weights", "verb": "clues advantages contacts hints tips roles"}),
    "mate": ("N", {"drink": "tea coffee beer wine juice", "friend": "friend partner buddy man brother husband wife"}),
    "mobile": (None, {"city": "Alabama Atlanta Memphis Birmingham Montgomery Tampa", "art": "sculpture toy decoration ornament", "adj": "wireless portable online cell digital active flexible"}),
    "polish": (None, {"nationality": "German Russian French Hungarian Czech", "wax": "paint wax clean shine refine varnish"}),
    "ravel": (None, {"name": "Mozart Debussy Beethoven Bach Stravinsky", "noun": "unravel tangle knot twist"}),
    "reading": (None, {"town": "London Bristol Leeds Philadelphia Oxford Swindon", "gerund": "writing studying seeing hearing learning books literature"}),
    "rodeo": (None, {"street": "Sunset Hollywood Madison Wilshire", "event": "circus festival race show cowboy fair"}),
    "row": (None, {"line": "line series column rank succession paddle sail", "quarrel": "fight argument dispute quarrel controversy scandal"}),
    "rows": (None, {"line": "lines series columns ranks piles", "quarrel": "fights arguments disputes quarrels controversies"}),
    "sake": (None, {"drink": "wine beer rice tea vodka whiskey", "benefit": "good benefit reason love purpose welfare"}),
    "tear": ("N", {"cry": "drop sob smile sweat raindrop", "rip": "hole cut injury crack split rupture gap"}),
    "tears": ("N", {"cry": "sobs drops grief laughter sweat emotion", "rip": "holes cuts injuries cracks splits ruptures"}),
    "minute": (None, {"tiny": "tiny small slight microscopic faint subtle", "time": "second hour moment day week mile"}),
    "invalid": (None, {"noun": "patient cripple veteran widow orphan sufferer", "adj": "void incorrect false unacceptable wrong illegal empty"}),
    "moped": (None, {"noun": "scooter motorcycle bicycle bike car truck", "past": "sulked wandered wept sat slept cried"}),
    "blessed": (None, {"adj": "holy sacred divine beloved glorious eternal", "past": "honored gifted praised given granted thanked"}),
    "read": ("V", {"past": "heard wrote saw studied knew told", "present": "hear write see study know tell"}),
    "reread": ("V", {"past": "heard wrote saw studied knew repeated", "present": "hear write see study know repeat"}),
    "misread": ("V", {"past": "heard wrote saw understood misunderstood", "present": "hear write see understand misunderstand"}),
}


MODEL = os.environ.get("SENSE_MODEL", "distilroberta-base")


def main():
    recs = [json.loads(l) for l in open(sys.argv[1], encoding="utf8")]
    tags = [l.split("\t")[0].strip() for l in open(sys.argv[2])]
    only = set(sys.argv[sys.argv.index("--words") + 1].split(",")) if "--words" in sys.argv else set(SUBS)
    cap = int(sys.argv[sys.argv.index("--max") + 1]) if "--max" in sys.argv else 10 ** 9
    by = collections.defaultdict(list)
    for i, (r, t) in enumerate(zip(recs, tags)):
        s = SUBS.get(r["word"].lower())
        if s and r["word"].lower() in only and (s[0] is None or t[:1] == s[0]):
            by[r["word"].lower()].append(i)
    rnd = random.Random(0)
    todo = [i for w in sorted(by) for i in (rnd.sample(by[w], cap) if len(by[w]) > cap else by[w])]
    todo.sort(key=lambda i: len(recs[i]["s"]))
    tok = AutoTokenizer.from_pretrained(MODEL)
    lm = AutoModelForMaskedLM.from_pretrained(MODEL, torch_dtype=torch.float32).eval()
    ids = {w: {r: [t[0] for x in subs.split() if len(t := tok.encode(" " + x, add_special_tokens=False)) == 1] for r, subs in rs.items()} for w, (_, rs) in SUBS.items()}
    torch.set_num_threads(4)
    t0, bs = time.time(), 32
    with open(sys.argv[3], "w") as f, torch.inference_mode():
        for k in range(0, len(todo), bs):
            b = todo[k:k + bs]
            txt = []
            for i in b:
                raw = recs[i]["s"].encode()
                left, right = raw[:recs[i]["a"]].decode()[-220:], raw[recs[i]["b"]:].decode()[:220]
                txt.append(left.rstrip() + tok.mask_token + right)
            e = tok(txt, return_tensors="pt", padding=True, truncation=True, max_length=128)
            h = lm.roberta(**e)[0]
            lg = lm.lm_head(h[e["input_ids"] == tok.mask_token_id]).log_softmax(-1)
            for i, p in zip(b, lg):
                sc = {r: float(torch.logsumexp(p[v], 0)) - math.log(len(v)) for r, v in ids[recs[i]["word"].lower()].items() if v}
                o = sorted(sc, key=sc.get, reverse=True)
                f.write(f"{i}\t{o[0]}\t{sc[o[0]] - sc[o[1]]:.3f}\n")
            if k // bs % 50 == 0:
                print(k, len(todo), f"{time.time() - t0:.0f}s", flush=True)


if __name__ == "__main__":
    main()
