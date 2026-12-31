"""Writes src/ti_verbs.tsv, the Tigrinya verb table (which consonant of a verb form is long), from word counts of free text.

  ti_verb_table.py count TigrinyaLargeTextDataset.jsonl > ti.cnt
  ti_verb_table.py table ti.cnt > src/ti_verbs.tsv

The text (MIT; only counts are used), with the revision the shipped table was made from:
  https://huggingface.co/datasets/mewaeltsegay/TigrinyaLargeText   eadcb77b   TigrinyaLargeTextDataset.jsonl

What comes from where:
  roots and their types   read off the counts (`roots`), without the four roots in NOT_ROOTS
  templates, endings, prefixes   written from the conjugation tables of the articles "Tigrinya verbs" and "Tigrinya grammar" of the English
                                 Wikipedia (CC BY-SA 4.0; revisions 1369304418 and 1369678301); no text of them is here
  corrections   made after comparing the marks with the output of HornMorpho 5.3.6 (Gasser, GPL-3.0) on frequent words, among them the
                length of the object endings. It is not read here and no list, code or data of it is included.

The method is the one of am_verb_table.py; the lines of the table are described in src/eth_verbs.rs.
"""
import collections, sys

from am_verb_table import count, emit

# consonants of the rows of eight letters from U+1200; ኸ and ቐ are k and kʼ after a vowel. `.` = no such row, or a labialized one
ROWS = ("h l ħ m s r s ʃ kʼ kʼ* kʼ kʼ* b v t tʃ h h* n ɲ ʔ k k* k k* w ʕ z ʒ j d d dʒ ɡ ɡ* . tʼ tʃʼ pʼ sʼ sʼ f p").split()
VOWELS = ["ə", "u", "i", "a", "e", "", "o"]
GUTTURAL = ("h", "ħ", "ʔ", "ʕ")


def split(ch):
    """(consonant, labialized, vowel) of a letter, "" for no vowel; None for another character"""
    row, order = divmod(ord(ch) - 0x1200, 8)
    if not 0 <= row < len(ROWS) or ROWS[row] == ".":
        return None
    c = ROWS[row]
    if c.endswith("*"):
        return c[:-1], True, VOWELS[order] if order < 6 else "?"
    return (c, True, "a") if order == 7 else (c, False, VOWELS[order])


BEFORE = ["", "ዝ", "ክ", "ዘይ", "ኣይ", "እናተ", "ከም", "ስለ", "እንተ", "ን", "ብ"]


def evidence(counts):
    """root -> how often each form was seen. The present writes the type: A ይሰብር, B ይብድል; so do the passive and the causative."""
    ev = collections.defaultdict(collections.Counter)
    schwa = lambda c, v: v == "ə" or v == "a" and c in GUTTURAL                  # gutturals write a for ə
    for w, n in counts.items():
        s = [split(c) for c in w]
        if None in s or not 3 <= len(s) <= 8:
            continue

        def at(i):
            x = s[i:i + 3]
            if len(x) < 3 or any(labial for _, labial, _ in x):
                return None
            return tuple(c for c, _, _ in x), tuple(v for _, _, v in x), w[i + 3:]

        for p in BEFORE:
            if not w.startswith(p):
                continue
            i = len(p)
            x = at(i)
            if x:
                t, v, rest = x
                if p in ("", "ዝ", "ኣይ", "ዘይ", "እንተ") and schwa(t[0], v[0]) and len(rest) <= 1:
                    if schwa(t[1], v[1]) and v[2] in ("ə", "u", "a"):
                        ev[t]["perf"] += n
                    if v[1] == "i" and v[2] in ("u", "a", "o", "ə", ""):
                        ev[t]["ger"] += n
                if p in ("ዝ", "ክ", "ዘይ", "ኣይ"):
                    if schwa(t[0], v[0]) and v[1] == "" and v[2] in ("", "u") and rest in ("", "ን"):
                        ev[t]["impA"] += n
                    if v == ("", "", "") and rest in ("", "ን") or v == ("", "", "u") and not rest:
                        ev[t]["impB"] += n
            x = at(i + 1)
            if not x:
                continue
            t, v, rest = x
            if w[i] in "ይት" and p in ("", "ኣ") and v[2] in ("", "u") and not rest:
                if schwa(t[0], v[0]) and v[1] == "":
                    ev[t]["impA_"] += n
                if v[:2] == ("", ""):
                    ev[t]["impB"] += n
                if v[0] == "" and schwa(t[1], v[1]):
                    ev[t]["jusA"] += n
            if len(rest) > 1:
                continue
            if w[i] == "ተ" and schwa(t[0], v[0]):
                if v[1] == "" and v[2] in ("ə", "a"):
                    ev[t]["passA"] += n
                if schwa(t[1], v[1]) and v[2] == "ə":
                    ev[t]["passB"] += n
                if v[1] == "i":
                    ev[t]["passger"] += n
            if w[i] == "ኣ" and schwa(t[1], v[1]) and v[2] in ("ə", "u") and v[0] in ("", "ə"):
                ev[t]["causB" if v[0] else "causA"] += n
            if w[i] == "ም" and v == ("", "a", ""):
                ev[t]["inf"] += n
    return ev


# nouns and names, and forms of በለ "said" with an object
NOT_ROOTS = {"b.r.k": "በረኻ desert, በረኸት (name)", "s.l.m": "ሰለሙን Solomon", "b.l.l": "ክብለለይ, forms of በለ", "b.l.n": "ክብለኒ ኣይበለን, forms of በለ"}
# words that only look like a verb form
NOT_VERBS = {"ዓለምና": "our world", "ዓለምኩም": "your world", "ዓለምካ": "your world", "ንዓለምና": "for our world",
             "ጥቅምቲ": "October", "መጋቢት": "March", "ብመጋቢት": "in March", "ንመጋቢት": "for March", "ተኣምር": "miracle"}


def roots(counts):
    """root -> A, B, or AB when both verbs exist (ሓለፈ passed and exceeded)"""
    out = {}
    for t, e in evidence(counts).items():
        if t[1] in GUTTURAL or ".".join(t) in NOT_ROOTS:
            continue
        # ይብደል is also the passive of B: it counts only beside ይሰብር
        a = e["passA"] + e["causA"] + min(e["jusA"], e["impA"]) + e["impA"]
        b = e["passB"] + e["causB"] + e["impB"]
        forms = ("perf", "ger", "passger", "inf", "impA", "impB", "passA", "passB", "jusA", "causA", "causB", "impA_")
        if e["perf"] + e["ger"] + e["passger"] < 5 or sum(e[k] >= 2 for k in forms) < 4 or a + b < 6:
            continue
        r = a / (a + b)
        out[t] = "A" if r > .95 or b < 3 and r > .75 else "B" if r < .05 or a < 3 and r < .2 else "AB"
    return out


# ---- grammar ----

RELATIVE = " ብ ን ከም ስለ እን ምስ ካብ ናይ እንተ ናብ ክሳብ ኣብ እቲ ነቲ".split(" ")
with_relative = lambda s: [p + a for p in RELATIVE for a in s.split(" ")]
# before the imperfect (I) and the jussive (J), and the same with the ə of the causative (i, j)
I = with_relative("ዝ ዘይ ዘይት ዘይን") + "ክ ክት ክን ከይ ከይት ከይን እት እን ንክ ንክት ንክን ንኽ ንኽት ንኽን ንከይ ኽ ኽት ኽን እንክ እንክት ኪ ንኪ ብእት ንእት ዚ ብዚ ንዚ ምእንቲክ".split()
J = "ይ ት ኣይ ኣይት ኣይን እ".split()
I_CAUSATIVE = with_relative("ዘ ዘየ ዘይተ ዘይነ") + "ከ ከተ ከነ ከየ ከይተ ከይነ እተ እነ ንከ ንከተ ንከነ ንኸ ኸ ኸተ ኸነ እንከ".split()
J_CAUSATIVE = "የ ተ ነ ኣየ ኣይተ ኣይነ".split()
PREFIXES = {
    "I": I, "J": J, "Y": I + J, "i": I_CAUSATIVE, "j": J_CAUSATIVE, "y": I_CAUSATIVE + J_CAUSATIVE,
    "P": " ዝ ኣይ ዘይ እንተ እና ከም ም ስለዝ ከምዝ እንተዘይ ብዝ ንዝ ካብዝ ኣብዝ ምስዝ እንተይ ናይዝ ስለዘይ ከምዘይ ብዘይ".split(" "),
    "n": ["ን"], "G": " ብ ን".split(" "), "N": " ን ብ ካብ ናይ ዘይ ከም ብዘይ".split(" "),
}
ENDINGS = {
    "P": "ə: ə:ት u: _:ኩ _:ካ _:ኪ _:ና _:ኩም _:ክን o: o:ም ə:ን",
    "T": "ə: ə:ት u: o: o:ም",
    "G": "u: a: ə: o:ም ə:ን _:ና _:ካ _:ኪ _:ኩም _:ክን",
    "0": "_:",
    "V": "u: i: a: o: ə:ኒ ə:ና ə:ካ o:ም ə:ኩም",
    "I": "_: u: i: a: o: ə:ኒ ə:ና ə:ካ o:ም ə:ኩም",
    "N": "_: u: a: o:ም ə:ን _:ና ə: _:ካ",
    "A": "i: i:ት _:ቲ i:ነት",
    "W": "i: u:",
    "U": "_: a:ት _:ነ!ት",
    "F": "i:",
    "a": "a:",
}
AFTER = " ን ኒ ና ካ ኩም ዎ ዋ ዎም ለይ ሉ ላ ሎም ልና ልካ ሉን ኒን ናን ካን ዎን ዋን ኩምን ኪ ክን ለን ወን ሎምን ላን".split(" ")
# roots whose middle consonant is w or j (ይመውት mäwwət, ይኸይድ xäyyəd), and roots that end in one, which is dropped (ይሰቲ sätti, ይፈቱ fättu; የድሊ yädəlli)
MIDDLE = "k.w.n m.w.t".split()
# s.t and f.t stand in the grammar; HornMorpho alone has the others with a long consonant
FINAL = "s.t f.t".split() + "d.l f.r ʕ.b kʼ.r b.k m.s d.k l.k sʼ.r s.r".split()
# object endings, long after ə
OBJECTS = "ኒ ና ካ ኪ ኩም ክን ሉ ላ ሎም ለን ለይ ዎ ዋ ዎም ወን"
# name, types, prefix set, slots > endings. _t passive, _a causative, rec reciprocal, frq repeated consonant
TEMPLATES = """
perf    A  P  1ə 2ə 3 > P
ger     A  G  1ə 2i 3 > G
impf    A  Y  1ə 2_! 3 > 0
impf    A  n  1ə 2_! 3 > 0
impf_s  A  Y  1ə 2_ 3 > V
impf_t  A  I  1_ 2ə! 3 > I
impf_m  M  Y  1ə 2_! 3 > 0
impf_w  W  Y  1ə 2_! > W
impf_wa W  y  1_ 2_! > W
part    A  N  1_ 2u 3 > U
part    B  N  1_ 2u! 3 > U
inst    B  N  መ 1ə 2ə! 3_ ታ > a
part_f  B  N  1_ 2_! 3_ ት > F
juss_t  A  J  1ə! 2ə 3 > I
impf_a  A  i  1_ 2_! 3 > 0
perf_a  A  P  ኣ 1_ 2ə 3 > P
ger_a   A  G  ኣ 1_ 2i 3 > G
perf_t  A  P  ተ 1ə 2_ 3 > T
ger_t   A  G  ተ 1ə 2i 3 > G
inf     A  N  ም 1_ 2a 3 > N
ag      A  N  1ə 2a 3 > A
perf    B  P  1ə 2ə! 3 > P
ger     B  G  1ə 2i! 3 > G
impf    B  Y  1_ 2_! 3 > I
juss    B  J  1ə 2_! 3 > I
perf_t  B  P  ተ 1ə 2ə! 3 > P
ger_t   B  G  ተ 1ə 2i! 3 > G
impf_t  B  Y  1_ 2ə! 3 > I
juss_t  B  J  1ə! 2ə! 3 > I
perf_a  B  P  ኣ 1ə 2ə! 3 > P
ger_a   B  G  ኣ 1ə 2i! 3 > G
impf_a  B  y  1_ 2_! 3 > I
juss_a  B  j  1ə 2_! 3 > I
inf     B  N  ም 1_ 2a! 3 > N
ag      B  N  1ə 2a! 3 > A
rec     AB Y  1a! 2ə 3 > I
rec_a   AB P  ኣ 1a! 2ə 3 > P
rec_ag  AB G  ኣ 1a! 2i 3 > G
rec_ai  AB y  1a! 2_ 3 > I
frq     AB Y  1ə! 2a 2ə 3 > I
frq_a   AB P  ኣ 1ə! 2a 2ə 3 > P
frq_ag  AB G  ኣ 1ə! 2a 2i 3 > G
frq_ai  AB y  1ə! 2a 2_ 3 > I
"""


def table(path):
    counts = {w: int(n) for w, n in (l.split("\t") for l in open(path, encoding="utf-8"))}
    emit(["Tigrinya verbs: which consonant is long. Written from the conjugation tables of the grammars; the roots and their types are read off word forms.",
          "T name, types, prefix set, slots (radical and vowel, _ none, ! long), endings"],
         PREFIXES, ENDINGS, AFTER, ("ə", OBJECTS), NOT_VERBS, TEMPLATES, roots(counts) | {tuple(x.split(".")): "M" for x in MIDDLE} | {tuple(x.split(".")): "W" for x in FINAL})


if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.argv[1] not in ("count", "table"):
        sys.exit(__doc__)
    count(sys.argv[2:]) if sys.argv[1] == "count" else table(sys.argv[2])
