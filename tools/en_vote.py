# /// script
# requires-python = ">=3.10"
# dependencies = ["wordfreq"]
# ///
"""Words whose first CMUdict pronunciation stands alone against other readings -> tools/en_vote.tsv (word<TAB>the reading that wins).

    uv run tools/en_vote.py --src SOURCES --model data-out/en.g2p > tools/en_vote.tsv

SOURCES holds cmudict.dict (BSD) and moby_mpron.txt (public domain). For a word outside the 10,000 or so most frequent ones, another
reading of the word (Moby's first, or a later one of CMUdict) replaces the first one of CMUdict when the letter-to-sound model reads
the word that way too, or when Moby and a later CMUdict entry agree against it. A nasal that is spelled and that only Moby has
(synapse, antinomy, calendula) is taken from Moby at once. Readings are compared without stress and without the choice of symbol for
one sound. An inflected or derived form follows its stem: it keeps the reading that has the stem's, and changes with it; a plural that
reads its stem in another way undoes the vote.

Names (words Moby has with a capital only) and French, Spanish, Italian and Latin endings keep CMUdict, and so does a word where the
readings differ in the unstressed first vowel only (abstain, embed). A row among the 30,000 most frequent words counts only when
tools/en_vote_read.txt, the list of rows read one by one, has it; "-word" there keeps CMUdict for a word further down.
Words of data/en_homograph.tsv and data/en_func.tsv, of tools/en_fix.tsv and tools/en_new.tsv are left alone.
"""
import argparse, os, re, subprocess, sys, unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
sys.path.insert(0, HERE)
from en_convert import arpa_to_espeak, load_cmudict
import en_moby

RARE = 3.25  # wordfreq's Zipf scale


def plain(s):
    s = unicodedata.normalize("NFC", s)
    for a, b in (("ˈ", ""), ("ˌ", ""), ("ː", ""), ("n̩", "ən"), ("ɾ", "t"), ("ʔ", "t"), ("ᵻ", "ɪ"), ("ɐ", "ə"), ("ʌ", "ə"), ("ɜ", "ɚ"), ("ɚɹ", "ɚ"), ("hw", "w"),
                 ("iɹ", "ɪɹ"), ("ɑɚ", "ɑɹ"), ("ʊɚ", "ʊɹ"), ("ɪɚ", "ɪɹ"), ("iɚ", "ɪɹ"), ("ɛɚ", "ɛɹ"), ("aɪɚ", "aɪɹ"), ("ʦ", "ts"), ("ʣ", "dz")):
        s = s.replace(a, b)
    return re.sub(r"(.)\1", r"\1", s)


def first_column(*path):
    return {l.split("\t")[0] for l in open(os.path.join(ROOT, *path), encoding="utf8") if "\t" in l and not l.startswith("#")}


def stems(w):
    """The words an inflected or derived form can come from: hoped -> hop, hope; belied -> bely, belie."""
    if w.endswith(("ies", "ied")):
        return [w[:-3] + "y", w[:-1]]
    if w.endswith("ily"):
        return [w[:-3] + "y"]
    ends = ("s", "es", "ed", "ing", "er", "ers", "ly", "ness", "ism", "ist", "ists", "ite", "ites", "ity", "ment", "ments", "able", "al", "ally")
    out = [w[: -len(suf)] + e for suf in ends for e in ("", "e") if w.endswith(suf) and len(w) - len(suf) + len(e) > 2]
    # fluorescence -> fluorescent
    return out + [w[:-2] + "t"] if w.endswith("nce") else out


def apart(p):
    """(a stem in t or d and -s is one affricate: aunt, aunts)"""
    return p.replace("ʦ", "ts").replace("ʣ", "dz")


def starts(p, stem):
    return apart(p).startswith(apart(stem))


def stem_reading(w, p):
    """The part of a stem's reading its forms share: without the t of fluorescent (fluorescence)."""
    return p[:-1] if w.endswith("nce") else p


def foreign_ending(w, first, win):
    """Does `win` lose the French, Spanish or Latin sound `first` gives the ending (fuselage, valet, louvre, hombre, cacti)?"""
    return (
        w.endswith(("age", "ages")) and "ʒ" in first and "ʒ" not in win
        or w.endswith(("et", "ets", "er", "ez")) and first.rstrip("z").endswith("eɪ") and not win.rstrip("z").endswith("eɪ")
        or w.endswith("re") and first.endswith("ɹə") and not win.endswith("ɹə")
        or w.endswith("i") and first.endswith("aɪ") and not win.endswith("aɪ")
        or w.endswith("ant") and first.endswith("ˈɑːnt") and not win.endswith("ˈɑːnt")
    )


def first_vowel_only(first, win):
    """abstain, embed: nothing but the vowel before the stressed syllable differs."""
    cut = lambda s: re.sub(r"^[aeiouæɑɔəɛɪʊʌᵻɐː]+", "", plain(s))
    return first[0] not in "ˈˌ" and win[0] not in "ˈˌ" and first[0] in "əɐɛɪᵻæ" and win[0] in "əɐɛɪᵻæ" and cut(first) == cut(win)


def anglicized(w, first, win):
    """Does `win` read by English rules a letter to which `first` gives its Spanish or Italian sound (jalapeno, Placido, Zedillo)?"""
    lost = lambda sound: sound in first and sound not in win
    return "j" in w and lost("h") or "gn" in w and lost("nj") or re.search("c[ei]", w) and "ch" not in w and lost("ʧ") or "ll" in w and "l" in win and "l" not in first


def main():
    from wordfreq import top_n_list, zipf_frequency

    ap = argparse.ArgumentParser()
    ap.add_argument("--src", required=True)
    ap.add_argument("--model", required=True)
    ap.add_argument("--nn-check", default=os.path.join(ROOT, "target", "release", "nn_check"))
    ap.add_argument("--list-new", action="store_true", help="also give the rows of frequent words nobody has read yet")
    a = ap.parse_args()
    keep = first_column("data", "en_homograph.tsv") | first_column("data", "en_func.tsv") | first_column("tools", "en_fix.tsv") | first_column("tools", "en_new.tsv")
    cmu = load_cmudict(os.path.join(a.src, "cmudict.dict"))
    moby = en_moby.load(os.path.join(a.src, "moby_mpron.txt"))
    rare = lambda w: w not in keep and re.fullmatch("[a-z]{3,}", w) and zipf_frequency(w, "en") < RARE
    name = en_moby.names(os.path.join(a.src, "moby_mpron.txt"))
    read = {l.strip() for l in open(os.path.join(HERE, "en_vote_read.txt"), encoding="utf8") if not l.startswith("#")}
    refused = {w[1:] for w in read if w.startswith("-")} | set(top_n_list("en", 30000)) - read
    if a.list_new:
        refused = {w[1:] for w in read if w.startswith("-")}
    first = {w: arpa_to_espeak(ps[0], w) for w, ps in cmu.items()}
    rows = []
    for w, ps in cmu.items():
        if not rare(w):
            continue
        later = [arpa_to_espeak(p, w) for p in ps[1:]]
        other = [arpa_to_espeak(p, w) for p in moby.get(w, [])[:1]]
        if other or later:
            rows.append((w, later, other))
    model = subprocess.run([a.nn_check, a.model], input="".join(r[0] + "\n" for r in rows), capture_output=True, text=True, check=True).stdout.split("\n")
    nasals = lambda s: len(re.findall("[nmŋ]", s))
    won, sure = {}, set()
    # (stems before their inflected forms)
    for (w, later, other), m in sorted(zip(rows, model), key=lambda r: len(r[0][0])):
        one, m, o = plain(first[w]), plain(m), plain(other[0]) if other else None
        stem = next((x for x in stems(w) if x in first and starts(first[w], stem_reading(w, first[x]))), None)
        changed = [stem_reading(w, won[x]) for x in stems(w) if x in won and w.endswith(("s", "ed", "ing", "er", "ly", "ness"))]
        win = None
        if o == one:
            sure.add(w)
            continue
        written = len(re.findall("[nm]+", w.replace("mn", "m")))
        if o and (m == o or m != one and o in map(plain, later) or nasals(one) < written <= nasals(o)):
            win = other[0]
        elif m != one:
            win = next((x for x in later if plain(x) == m), None)
        if w in refused or w in name or win and (foreign_ending(w, first[w], win) or first_vowel_only(first[w], win)):
            continue
        if win and not (w.endswith("s") and one[-1] in "sz" and win[-1] not in "szʦʣ") and not (stem and not starts(win, stem_reading(w, won.get(stem, first[stem])))) and not (changed and not any(starts(win, x) for x in changed)) and not anglicized(w, first[w], win):
            won[w] = win
    while True:
        for w in first:
            if w in won or w in sure or not rare(w):
                continue
            x = next((x for x in stems(w) if x in won and starts(first[w], first[x]) and first[w] != first[x]), None)
            if x and (w not in refused or x in read and "-" + w not in read):
                won[w] = (apart(won[x]) + apart(first[w])[len(apart(first[x])) :]).replace("ts", "ʦ").replace("dz", "ʣ")
        # kilometer goes with kilometers
        bad = {w for w in won if not w.endswith("s") and any(x in first and not starts(won.get(x, first[x]), won[w]) for x in (w + "s", w + "es"))}
        if not bad:
            break
        won = {w: p for w, p in won.items() if w not in bad and not bad & set(stems(w))}
        sure |= bad | {w for w in first if bad & set(stems(w))}
    for w in sorted(won):
        print(f"{w}\t{unicodedata.normalize('NFD', won[w])}")


if __name__ == "__main__":
    main()
