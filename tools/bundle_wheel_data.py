#!/usr/bin/env python3
"""Copy the permissively licensed data files into the Python wheel.

The wheel bundles ``bindings/python/python/polyg2p/data/`` (see pyproject.toml),
so ``Phonemizer()`` works with no arguments. Only Apache/BSD-compatible files
go in (CC0 counts: the NST Swedish lexicon `sv-nst.lex`); the CC BY-SA Wiktionary lexicons (de, it, uk, nl, sv, pt) stay out and
can be added at run time with ``POLYG2P_DATA`` or ``Phonemizer(data_dir=...)``.
The heteronym context models (``<lang>-ctx.g2p``, docs/heteronyms.md) have CC BY-SA labels in their chain
and stay out for the same reason; ``ru-ctx.g2p`` is compiled into the crate.

usage: tools/bundle_wheel_data.py [DATA_DIR]   (default: data-out)
"""
from __future__ import annotations

import os
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEST = os.path.join(ROOT, "bindings", "python", "python", "polyg2p", "data")

# file -> licence of its source
ALLOW = {
    "en.lex": "CMUdict (BSD-style) + Moby Pronunciator (public domain) + tools/en_new.tsv and tools/en_fix.tsv",
    "en.g2p": "trained on the entries of en.lex (CMUdict, BSD-style + Moby Pronunciator, public domain)",
    "en_homograph.g2p": "trained on CC BY, CC0 and public-domain text (tools/train_homograph_clean.py; docs/en_homograph_licence_notes.txt)",
    "ru_accents.lex": "RUAccent dictionaries (MIT)",
    "ru_homographs.lex": "RUAccent dictionaries (MIT)",
    "ru_suffix.lex": "RUAccent dictionaries (MIT)",
    "ru_yo.lex": "RUAccent dictionaries (MIT)",
    "ru_yo_homographs.lex": "RUAccent dictionaries (MIT)",
    "da.lex": "NST Danish pronunciation lexicon (CC0), tools/da_build_lex.py",
    "da.g2p": "trained on the NST Danish pronunciation lexicon (CC0), tools/train_lex_g2p.py",
    "sv.g2p": "trained on the NST Swedish pronunciation lexicon (CC0 1.0), tools/train_lex_g2p.py",
    "da-read.lex": "readings by da.g2p of frequent words of NST N-gram Danish News Text (CC0), tools/read_words.py",
    "sv-read.lex": "readings by sv.g2p of frequent words of NST N-gram Swedish (CC0), tools/read_words.py",
    "de.l2s": "trained on Viëtor 1921 (CC0 1.0; tools/de_build_lex.py)",
    "de-vietor.lex": "Viëtor 1921 (CC0 1.0; tools/de_build_lex.py)",
    "nb.l2s": "trained on NB Uttale, Språkbanken (CC0; tools/nb_build_lex.py)",
    "nb.lex": "NB Uttale, Språkbanken (CC0; tools/nb_build_lex.py)",
    "lb.l2s": "trained on the Lëtzebuerger Online Dictionnaire (CC0), tools/lb_build_lex.py",
    "lb.lex": "Lëtzebuerger Online Dictionnaire (CC0), tools/lb_build_lex.py",
    "af.l2s": "trained on the NCHLT-inlang (CC BY 3.0) and Lwazi (CC BY 2.5 ZA) dictionaries, tools/af_build_lex.py",
    "af.lex": "NCHLT-inlang (CC BY 3.0) and Lwazi (CC BY 2.5 ZA) dictionaries, tools/af_build_lex.py",
    "nl-int.lex": "main stress and vowels of the Dutch list of the Instituut voor de Nederlandse Taal in ipa-dict (CC BY), tools/nl_build_lex.py",
    "ar-msa.g2p": "own training on CATT labels (Apache-2.0) of UN, CC BY and CC0 text (tools/ar_msa_data.py)",
    "sv-nst.lex": "NST Swedish pronunciation lexicon, Språkbanken (CC0 1.0; tools/sv_nst_lex.py)",
    "zh.lex": "Unihan, jieba, McBopomofo, AISHELL, THCHS-30, OpenCC (Unicode, MIT, Apache-2.0; tools/build_zh.py)",
    "yue.lex": "rime-cantonese, HKCanCor (CC BY 4.0), ToJyutping (BSD-2), Unihan, OpenCC; tools/build_yue.py",
    "fa.g2p": "trained on HomoRich-G2P-Persian (CC0) and Tatoeba (CC BY 2.0 FR) text, tools/train_reader.py, tools/distill_reader.py",
    "fa-read.tsv": "HomoRich-G2P-Persian (CC0), tools/fa_read_words.py",
    "prs-read.tsv": "HomoRich-G2P-Persian (CC0), Tajik words of HPLT 2.0 (packaging CC0), ur-read.tsv (CC0), tools/prs_words.py",
    "ur.g2p": "trained on Wikidata, IndicCorpV2, Common Voice and HomoRich text (CC0), tools/train_reader.py",
    "ur-read.tsv": "Wikidata spelling pairs (CC0) and own readings, tools/ur_lexicon.py",
    "ps.g2p": "trained on the Open Pashto-English Dictionary (CC BY 4.0), tools/ps_rows.py, tools/train_reader.py",
    "ps-read.tsv": "words of the Open Pashto-English Dictionary (CC BY 4.0) that ps.g2p misreads, tools/ps_list.py",
}

# hand-written tables kept in packs/ (no third-party data) -> licence
PACKS = {
    "am-suffix.tsv": "hand-written Amharic suffix gemination rules (Apache-2.0)",
}


def main() -> None:
    src = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "data-out")
    missing = [f for f in ALLOW if not os.path.isfile(os.path.join(src, f))]
    if missing:
        sys.exit(f"missing in {src}: {', '.join(missing)} (run tools/build_data.py first)")
    # an older file of the same name was trained on GPL and share-alike text; the one that ships has the node "endings"
    with open(os.path.join(src, "ar-msa.g2p"), "rb") as f:
        if b'"endings"' not in f.read(1 << 16):
            sys.exit(f"{src}/ar-msa.g2p is not the file of tools/train_ar_msa.py: it must not go in the wheel")
    if os.path.isdir(DEST):
        shutil.rmtree(DEST)
    os.makedirs(DEST)
    total = 0
    for f, lic in ALLOW.items():
        shutil.copy2(os.path.join(src, f), os.path.join(DEST, f))
        size = os.path.getsize(os.path.join(DEST, f))
        total += size
        print(f"{f:24s} {size / 1e6:6.1f} MB  {lic}")
    for f, lic in PACKS.items():
        shutil.copy2(os.path.join(ROOT, "packs", f), os.path.join(DEST, f))
        size = os.path.getsize(os.path.join(DEST, f))
        total += size
        print(f"{f:24s} {size / 1e6:6.1f} MB  {lic}")
    # the licence texts travel with the data: LICENSE (Apache-2.0) and NOTICE (CMUdict, RUAccent, Britfone, ... notices)
    for f in ("LICENSE", "NOTICE"):
        shutil.copy2(os.path.join(ROOT, f), os.path.join(DEST, f))
        print(f"{f:24s} licence text")
    print(f"{'total':24s} {total / 1e6:6.1f} MB -> {DEST}")


if __name__ == "__main__":
    main()
