#!/usr/bin/env python3
"""Build data/ru_hom_single.tsv: forms RUAccent's homograph table (MIT) lists with several stress candidates, but that RUAccent
itself (its context model, MIT) reads with one and the same stress in nearly every sentence. The context student must not choose
among candidates for such a form: it can only get it wrong (могут, быстро, гораздо, живы ...). Forms read in more than one way
(руки, ноги, дома, ...) stay with the student.

    python3 tools/ru_single_stress.py HOMOGRAPHS.tsv.gz data/ru_hom_single.tsv LABELS.jsonl ...

LABELS.jsonl is the output of tools/ru_label_ruaccent.py: "t" the sentence, "s" one character per letter, "1" on a stressed vowel.
A form is kept with MIN_READINGS sentences or more and MIN_SHARE of them agreeing. Left out: a feminine past tense of the verbs
that stress its ending (поняла́, начала́, налила́, вила́, зажила́), where RUAccent puts the accent on another vowel.
Output rows: form <TAB> stressed vowel (0-based, counting vowels) <TAB> RUAccent.
"""
import collections
import gzip
import json
import re
import sys

VOWELS = set("аеёиоуыэюя")
MIN_READINGS, MIN_SHARE = 10, 0.99
FEMININE = re.compile("(?!вы).*(ня|ча|ли|ви|(за|о|про|пере|до|при|по|на|об|из|у|вы|с)жи)ла(сь)?|(ви|ли|жи)ла(сь)?")


def main():
    hom_path, out_path, *labels = sys.argv[1:]
    hom = {l.split("\t")[0] for l in gzip.open(hom_path, "rt", encoding="utf8")}
    read, seen = collections.defaultdict(collections.Counter), set()
    for path in labels:
        for line in open(path, encoding="utf8"):
            row = json.loads(line)
            t, s = row["t"], row["s"]
            if "a" in row or t in seen:  # "a": an augmented copy of another row
                continue
            seen.add(t)
            for m in re.finditer("[а-яё]+", t):
                k = s.find("1", m.start(), m.end()) if m[0] in hom else -1
                if k >= 0:
                    read[m[0]][sum(c in VOWELS for c in t[m.start():k])] += 1
    n = 0
    with open(out_path, "w", encoding="utf8") as f:
        f.write("# Russian homograph-table forms that RUAccent (MIT) reads with one stress; built by tools/ru_single_stress.py\n")
        f.write("# form <TAB> stressed vowel (0-based) <TAB> source\n")
        for w in sorted(read):
            (k, c), = read[w].most_common(1)
            if FEMININE.fullmatch(w) and k != sum(c in VOWELS for c in w.removesuffix("сь")) - 1:
                continue
            if read[w].total() >= MIN_READINGS and c / read[w].total() >= MIN_SHARE:
                f.write(f"{w}\t{k}\tRUAccent\n")
                n += 1
    print(len(seen), "sentences,", n, "rows", file=sys.stderr)


if __name__ == "__main__":
    main()
