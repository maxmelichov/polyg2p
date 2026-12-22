"""Thai word list with costs for word segmentation -> data/th_words.txt.

    uv run tools/th_build_words.py words_th.txt tnc_freq.txt > data/th_words.txt

Both inputs are files of the PyThaiNLP project (pythainlp/corpus/), released under CC0 1.0 (corpus_license.md there):
`words_th.txt`, a list of Thai words, and `tnc_freq.txt`, word counts from the Thai National Corpus.

A word costs round(8 * ln(total / count)); a listed word without a count gets a count of 0.3. Compounds that the
rest of the list already splits into two or more counted words are left out (`การกินอยู่` = การ + กิน + อยู่), unless a
later part is one that takes a linking vowel (LINKING, `สถานภาพ`) or an earlier one looks like a bound Indic stem (BOUND,
`พันธ`-), so that the reading of the whole stays right.
One output line per cost: the cost, a tab, the words separated by spaces.
"""
import collections
import math
import re
import sys

THAI = re.compile("^[ก-ฮ][ก-ฮะ-ฺเ-ๅ็-์]*$|^[เ-ไ][ก-ฮะ-ฺเ-ๅ็-์]+$")
SIGNS = set("ะัาำิีึืฺุู็่้๊๋์ํๅ")
LINKING = """กรรม การ ภาพ ศาสตร์ ธรรม วิทยา ชาติ บาล ภัณฑ์ ยนตร์ ศิลป์ ศิลปะ สถาน ศึกษา ภูมิ บุคคล บัตร สมบัติ ทาน กิจ กร โยธิน วิถี
พันธุ์ ทัณฑ์ วงศ์ บดี ธานี บุตร ธิดา ทูต ฐาน ลักษณ์ ลักษณะ สาร กถา คาม ประโยชน์ ประเพณี ประสงค์ โรค เวช เวชกรรม นิยม นาถ ปักษ์
ราช ราชา สมัย สภา ศักดิ์ ศรี สิทธิ์ ศักราช อาณาจักร จักร จักรี เทพ เทวี โลก โทษ ภัย พล มนตรี มารดา มาตุ มิตร""".split()


BOUND = set("ฐฒธชณถศษภฎฏทพตลรข")


def main():
    words = {w.strip() for w in open(sys.argv[1], encoding="utf8")}
    count = {}
    for line in open(sys.argv[2], encoding="utf8"):
        c = line.rstrip("\n").split("\t")
        if len(c) == 2 and c[1].isdigit():
            count[c[0]] = int(c[1])
    total = sum(count.values())
    keep = {w for w in words if THAI.match(w) and len(w) > 1}
    keep |= {w for w, n in count.items() if n >= 100 and len(w) >= 4 and THAI.match(w)}
    cost = {w: round(8 * math.log(total / max(count.get(w, 0), 0.3))) for w in keep}
    core = {w for w in keep if count.get(w, 0) >= 20 and len(w) > 1}
    longest = max(map(len, core))

    def splits(w):
        """Can w be cut into two or more core words?"""
        best = {0: 0}
        for j in range(2, len(w) + 1):
            if j < len(w) and w[j] in SIGNS:
                continue
            for i in range(max(0, j - longest), j - 1):
                if i in best and w[i:j] in core and (i, j) != (0, len(w)):
                    if i and any(w.startswith(x, i) for x in LINKING):
                        return False
                    if j < len(w) and w[j - 1] in BOUND and count[w[i:j]] < 3000:
                        return False
                    best[j] = best[i] + 1
                    break
        return best.get(len(w), 0) >= 2

    rows = collections.defaultdict(list)
    for w in keep:
        if count.get(w, 0) < 300 and splits(w):
            continue
        rows[cost[w]].append(w)
    for c in sorted(rows):
        print(c, " ".join(sorted(rows[c])), sep="\t")
    print(sum(map(len, rows.values())), "words of", len(keep), file=sys.stderr)


if __name__ == "__main__":
    main()
