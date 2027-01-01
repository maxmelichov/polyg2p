# /// script
# requires-python = ">=3.9"
# dependencies = ["phonemizer", "espeakng-loader", "wordfreq[cjk]"]
# ///
"""Word accuracy of polyg2p vs espeak-ng against Wiktionary (WikiPron) pronunciations.

Both systems' outputs and the gold variants are collapsed to a shared broad phone
set so notation choices (flaps, length marks, glide spelling, stress marks —
WikiPron has none) don't count, only real pronunciation differences.

usage: eval_acc.py LANG [--data DIR] [--top N] [--words FILE] [--label NAME]
"""
import os
SRC = os.environ.get("POLYG2P_SRC", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "sources"))
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
import argparse, collections, os, re, subprocess, sys, unicodedata

import espeakng_loader
from phonemizer.backend.espeak.wrapper import EspeakWrapper
EspeakWrapper.set_library(espeakng_loader.get_library_path()); EspeakWrapper.set_data_path(espeakng_loader.get_data_path())
from phonemizer.backend import EspeakBackend
from phonemizer.separator import Separator
from wordfreq import word_frequency, top_n_list

GOLD = {"en": "eng_latn_us_broad.tsv", "es": "spa_latn_ca_broad.tsv", "it": "ita_latn_broad.tsv", "de": "deu_latn_broad.tsv",
        "fr": "fra_latn_broad.tsv", "pt": "por_latn_bz_broad.tsv", "pl": "pol_latn_broad.tsv", "uk": "ukr_cyrl_narrow.tsv",
        "tr": "tur_latn_broad.tsv", "nl": "nld_latn_broad.tsv", "cs": "ces_latn_narrow.tsv", "el": "ell_grek_broad.tsv",
        "ro": "ron_latn_broad.tsv", "hu": "hun_latn_narrow.tsv", "fi": "fin_latn_broad.tsv", "sv": "swe_latn_broad.tsv",
        "id": "ind_latn_broad.tsv", "ca": "cat_latn_central.tsv", "ar": "ara_arab_broad.tsv",
        "ru": "rus_cyrl_narrow.tsv", "sk": "slk_latn_broad.tsv", "et": "est_latn_broad.tsv", "lv": "lav_latn_narrow.tsv",
        "bg": "bul_cyrl_narrow.tsv", "hr": "hbs_latn_broad.tsv", "sl": "slv_latn_broad.tsv", "lt": "lit_latn_narrow.tsv", "da": "dan_latn_narrow.tsv",
        "sw": "swa_latn_broad.tsv", "ha": "hau_latn_broad.tsv", "zu": "zul_latn_broad.tsv", "xh": "xho_latn_narrow.tsv", "af": "afr_latn_broad.tsv"}
ESPEAK = {"en": "en-us", "es": "es", "it": "it", "de": "de", "fr": "fr-fr", "pt": "pt-br", "pl": "pl", "uk": "uk", "tr": "tr",
          "nl": "nl", "cs": "cs", "el": "el", "ro": "ro", "hu": "hu", "fi": "fi", "sv": "sv", "id": "id", "ca": "ca", "ar": "ar",
          "ru": "ru", "sk": "sk", "et": "et", "lv": "lv", "bg": "bg", "hr": "hr", "sl": "sl", "lt": "lt", "da": "da", "sw": "sw", "af": "af", "om": "om"}
# Indic abugidas (see docs/results/<code>.md)
GOLD.update({"hi": "hin_deva_broad.tsv", "mr": "mar_deva_broad.tsv", "ne": "nep_deva_narrow.tsv", "bn": "ben_beng_rarh_broad.tsv",
             "pa": "pan_guru_broad.tsv", "gu": "guj_gujr_broad.tsv", "ta": "tam_taml_broad.tsv", "te": "tel_telu_broad.tsv",
             "kn": "kan_knda_broad.tsv", "ml": "mal_mlym_broad.tsv", "si": "sin_sinh_broad.tsv"})
ESPEAK.update({c: c for c in "hi mr ne bn pa gu ta te kn ml si".split()})
GOLD.update({"ko": "kor_hang_narrow.tsv", "vi": "vie_latn_hanoi_narrow.tsv", "ka": "kat_geor_narrow.tsv", "hy": "hye_armn_e_broad.tsv", "kk": "kaz_cyrl_narrow.tsv", "uz": "uzb_latn_broad.tsv", "az": "aze_latn_narrow.tsv", "sq": "sqi_latn_broad.tsv", "tl": "tgl_latn_broad.tsv", "ms": "msa_latn_broad.tsv", "eo": "epo_latn_broad.tsv", "la": "lat_latn_clas_narrow.tsv", "mn": "mon_cyrl_broad.tsv", "be": "bel_cyrl_narrow.tsv", "lb": "ltz_latn_broad.tsv", "zh": "cmn_hani_standard_broad.tsv", "yue": "yue_hani_standard_broad.tsv", "sr": "hbs_cyrl_broad.tsv", "bs": "hbs_latn_broad.tsv", "mk": "mkd_cyrl_narrow.tsv", "nb": "nob_latn_broad.tsv", "vi-vn-x-south": "vie_latn_saigon_narrow.tsv", "vi-vn-x-central": "vie_latn_hue_narrow.tsv"})
ESPEAK.update({"ko": "ko", "vi": "vi", "ka": "ka", "hy": "hy", "kk": "kk", "uz": "uz", "az": "az", "sq": "sq", "ms": "ms", "eo": "eo", "la": "la", "be": "be", "lb": "lb", "zh": "cmn", "yue": "yue", "sr": "sr", "bs": "bs", "mk": "mk", "nb": "nb"})
# Thai and Lao are scored with their tones by tools/eval_rules.py
# languages beyond the original four plug their collapse rules in as tools/collapse_<lang>.py (def collapse(s) -> s)
import importlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from test_words import COUNTED, held_out, is_test, left_out, not_held_out


def _plugin_raw(lang):
    try:
        return getattr(importlib.import_module(f"collapse_{lang.replace('-', '')}"), "collapse_raw", None)
    except ImportError:
        return None


def _plugin(lang):
    try:
        return importlib.import_module(f"collapse_{lang.replace('-', '')}").collapse
    except ImportError:
        return None
CLI = os.environ.get('G2P_CLI', os.path.join(ROOT, 'target', 'release', 'g2p'))

COMMON = [("t͡s", "ts"), ("t͡ʃ", "tʃ"), ("d͡ʒ", "dʒ"), ("d͡z", "dz"), ("ʦ", "ts"), ("ʧ", "tʃ"), ("ʤ", "dʒ"), ("ʣ", "dz"),
          ("͡", ""), ("g", "ɡ"), ("ˈ", ""), ("ˌ", ""), (".", ""), (" ", ""), ("‿", ""), ("ʰ", ""), ("ʲ", "ʲ")]
SYLL = [("l̩", "əl"), ("n̩", "ən"), ("m̩", "əm"), ("ɹ̩", "əɹ")]


LENIENT = False


def collapse(s, lang):
    s = unicodedata.normalize("NFC", s.strip())
    # a plugin may define collapse_raw(s) to see the string before the common
    # stripping (nasal tildes, stress) removes detail the language needs
    f0 = _plugin_raw(lang)
    if f0:
        s = f0(s)
    for a, b in [("ʤː", "ddʒ"), ("ʧː", "ttʃ"), ("ʦː", "tts"), ("ʣː", "ddz"), ("t͡sː", "tts"), ("d͡zː", "ddz"),
                 ("t͡ʃː", "ttʃ"), ("d͡ʒː", "ddʒ"), ("tsː", "tts"), ("dzː", "ddz"), ("tʃː", "ttʃ"), ("dʒː", "ddʒ")]:
        s = s.replace(a, b)
    for a, b in SYLL:
        s = s.replace(a, b)
    for a, b in COMMON:
        s = s.replace(a, b)
    s = s.replace("̯", "").replace("̩", "").replace("̃", "")
    for mark in ("̟", "̝", "̞", "̠", "̪", "̥", "̬", "̹", "̜", "̈", "ʷ"):
        s = s.replace(mark, "")
    if lang == "en":
        s = s.replace("ɜː", "əɹ").replace("ɜ", "əɹ").replace("ɝ", "əɹ").replace("ɚ", "əɹ")
        s = s.replace("ː", "")
        for a, b in [("ɾ", "t"), ("ʔ", "t"), ("ᵻ", "ɪ"), ("ɐ", "ə"), ("ʌ", "ə"), ("r", "ɹ"), ("ɫ", "l"), ("ɒ", "ɑ"),
                     ("oʊ", "o"), ("eɪ", "e"), ("əʊ", "o")]:
            s = s.replace(a, b)
        for a, b in [("ɛəɹ", "ɛɹ"), ("ɪəɹ", "ɪɹ"), ("iəɹ", "ɪɹ"), ("iɹ", "ɪɹ"), ("ʊəɹ", "ʊɹ"), ("ɑəɹ", "ɑɹ"),
                     ("ʍ", "w"), ("eɹ", "ɛɹ"), ("aɪəɹ", "aɪɹ"), ("aʊəɹ", "aʊɹ")]:
            s = s.replace(a, b)
        s = s.replace("ɔɹ", "oɹ")
        s = re.sub("ɹ+", "ɹ", s)
        if LENIENT:
            s = s.replace("ɪ", "ə")
    elif lang == "es":
        s = s.replace("ː", "")
        for a, b in [("β", "b"), ("ð", "d"), ("ɣ", "ɡ"), ("ɟʝ", "j"), ("ʝ", "j"), ("ɛ", "e"), ("ɔ", "o"), ("ɪ", "i"),
                     ("ʊ", "u"), ("ŋ", "n"), ("ɱ", "m"), ("χ", "x"), ("j", "i"), ("w", "u")]:
            s = s.replace(a, b)
        s = re.sub(r"ɡ(?=[ptkθsfx])", "k", s)  # allophonic voicing before voiceless consonants
    elif lang == "it":
        s = re.sub(r"(.)ː", r"\1\1", s)
        for a, b in [("ɪ", "i"), ("ʊ", "u"), ("ɾ", "r"), ("ŋ", "n"), ("j", "i"), ("w", "u"), ("z", "s")]:
            s = s.replace(a, b)
        for a, b in [("ʎʎ", "ʎ"), ("ɲɲ", "ɲ"), ("ʃʃ", "ʃ"), ("ttʃ", "tʃ"), ("ddʒ", "dʒ"), ("tts", "ts"), ("ddz", "dz"),
                     ("dds", "ds")]:
            s = s.replace(a, b)
    elif lang == "de":
        s = s.replace("ʔ", "")
        for a, b in [("ʁ", "r"), ("ʀ", "r"), ("ɾ", "r"), ("χ", "x"), ("ʋ", "v"), ("ɔɪ", "ɔʏ"), ("ɔø", "ɔʏ"), ("ɑ", "a"),
                     ("ɜ", "ɐ")]:
            s = s.replace(a, b)
        s = s.replace("ː", "")
        s = s.replace("ˑ", "").replace("ɐ", "ər")
        s = re.sub(r"([aeiouyøɛɪʊʏœɔ])ər", r"\1r", s)
        s = re.sub(r"ɪ(?=[aeiouyøɛʊʏœɔə])", "i", s)  # espeak writes ɪ before a vowel
        s = re.sub(r"(?<=[^aeiouyøɛɪʊʏœɔə])j(?=[aeiouyøɛʊʏœɔə])", "i", s)  # the glide of -tion/-ien: j, i̯ or ɪ
        s = re.sub(r"[eɛ]r(?=[^aeiouyøɛɪʊʏœɔə]|$)", "ər", s)  # vocalized r after e/ɛ
        s = s.replace("ən", "n").replace("əl", "l").replace("əm", "m")
    else:
        f = _plugin(lang)
        if f:
            s = f(s)
    return s


def edit(a, b):
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb)))
        prev = cur
    return prev[-1]


def load_gold(lang):
    g = collections.defaultdict(set)
    for line in open(os.path.join(SRC, GOLD[lang]), encoding="utf8"):
        w, p = line.rstrip("\n").split("\t")
        w = unicodedata.normalize("NFC", w)
        if not left_out(lang, w):
            g[w].add(p)
    return g


def ours(words, lang, data):
    if not held_out(CLI, lang) and any(map(is_test, words)):
        print(not_held_out(CLI, lang), file=sys.stderr)
    cmd = [CLI, lang] + (["--data", data] if data else [])
    out = subprocess.run(cmd, input="\n".join(words) + "\n", capture_output=True, text=True, check=True).stdout.split("\n")
    return [o.rstrip(".,!?;:") for o in out[: len(words)]]


def espeak(words, lang):
    b = EspeakBackend(ESPEAK[lang], with_stress=True, language_switch="remove-flags")
    # one job: the workers of a second one load the espeak-ng of the system, which may be another version
    return b.phonemize(words, separator=Separator(phone="", word=" "), strip=True, njobs=1)


def score(words, preds, gold, lang, weights):
    tot = ok = 0.0
    per_e = per_n = 0
    for w, p in zip(words, preds):
        cands = {collapse(x, lang) for x in gold[w]}
        cp = collapse(p, lang)
        wt = weights[w]
        tot += wt
        if cp in cands:
            ok += wt
            best = 0
        else:
            best = min(edit(cp, c) for c in cands)
        per_e += best
        per_n += min(len(c) for c in cands)
    return ok / tot, per_e / max(per_n, 1)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("lang")
    ap.add_argument("--data", default=None)
    ap.add_argument("--top", type=int, default=20000)
    ap.add_argument("--words", default=None, help="file of words to evaluate (uniform weights)")
    ap.add_argument("--text", help="frequent words and their weights from this text (for a language wordfreq has no list for)")
    ap.add_argument("--all", action="store_true", help="every word in the gold list (uniform weights)")
    ap.add_argument("--label", default="")
    ap.add_argument("--wide", action="store_true", help="the coarse fold of tools/wide_fold.py for both systems")
    ap.add_argument("--no-espeak", action="store_true")
    ap.add_argument("--show", type=int, default=0)
    ap.add_argument("--lenient", action="store_true", help="en: treat unstressed ɪ/ə as equal")
    a = ap.parse_args()
    if a.wide:  # one coarse fold for every language and both systems instead of the language's own
        from wide_fold import wide

        globals()["collapse"] = lambda s, lang: wide(s)
    global LENIENT
    LENIENT = a.lenient
    lang = a.lang
    if lang not in GOLD:
        print(f"[{lang}] no gold pronunciation list for this language (nothing to score against); skipping")
        sys.exit(0)
    gold = load_gold(lang)
    if a.all:
        words = [w for w in gold if all(c.isalpha() or c in "'’-·" or unicodedata.category(c) in ("Mn", "Mc") for c in w)]
        weights = {w: 1.0 for w in words}
        kind = f"all {len(words)} gold words (uniform)"
    elif a.words:
        words = [w.strip() for w in open(a.words, encoding="utf8") if w.strip() in gold]
        weights = {w: 1.0 for w in words}
        kind = f"{len(words)} listed words (uniform)"
    elif a.text:
        count = collections.Counter(re.findall(r"[^\W\d_]+(?:['’][^\W\d_]+)*", unicodedata.normalize("NFC", open(a.text, encoding="utf8").read()).lower()))
        weights = {}
        for w, n in count.most_common(a.top):
            for k in ((w, w.capitalize()) if len(w) > 1 else (w,)):
                if k in gold:
                    weights[k] = n
                    break
        words = list(weights)
        kind = f"top {len(words)} words of {os.path.basename(a.text)} (weighted by count, {sum(weights.values()) / sum(count.values()):.0%} of its words)"
    else:
        try:
            cand = top_n_list(lang, a.top * 3)
        except LookupError:
            print(f"[{lang}] wordfreq has no word list for this language; use --all or --words FILE")
            sys.exit(0)
        words = []
        for w in cand:
            # WikiPron keys are case-sensitive (German nouns); try both
            # single capital letters are letter names in WikiPron ("A" = aː), not the word
            for k in ((w, w.capitalize()) if len(w) > 1 else (w,)):
                if k in gold:
                    words.append(k)
                    break
            if len(words) >= a.top:
                break
        weights = {w: word_frequency(w.lower(), lang) for w in words}
        if words and not sum(weights.values()):
            # wordfreq has no list for this language (ka, hy, ...): no frequency to weight by, so score uniformly
            weights = {w: 1.0 for w in words}
            print(f"[{lang}] no word-frequency data: scoring the {len(words)} words uniformly (use --all or --words)")
        kind = f"top {len(words)} frequent words (frequency-weighted)"
    if not words:
        sys.exit(f"[{lang}] no words to score (no frequency list overlaps the gold list; use --all or --words FILE)")
    po = ours(words, lang, a.data)
    acc, per = score(words, po, gold, lang, weights)
    print(f"[{lang}] {kind} {a.label}")
    print(f"  polyg2p : word acc {acc:.1%}   PER {per:.1%}")
    if lang in COUNTED:  # the other words are in the counts of every build
        print("            " + ("held out for the test words among these only" if held_out(CLI, lang) else "not held out: its tables are counted from all these words"))
    if lang not in ESPEAK and not a.no_espeak:
        print(f"  espeak  : no espeak-ng voice mapped for '{lang}' (use --no-espeak to silence this)")
    elif not a.no_espeak:
        pe = espeak(words, lang)
        acc_e, per_e = score(words, pe, gold, lang, weights)
        print(f"  espeak  : word acc {acc_e:.1%}   PER {per_e:.1%}")
    if a.show:
        n = 0
        for w, p in zip(words, po):
            cands = {collapse(x, lang) for x in gold[w]}
            if collapse(p, lang) not in cands:
                print("   ", w, collapse(p, lang), sorted(cands)[:3])
                n += 1
                if n >= a.show:
                    break


if __name__ == "__main__":
    main()
