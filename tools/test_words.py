"""The test part of every word list: sha256(word) % 5 == 0. No rule is made from these words and no score comes from a build that has seen them.

The tables of counts that ship (COUNTED) are counted from all words, test words included, so the program as shipped has no held-out score in these
languages: tools/held_out_build.py makes the one that is scored (docs/test-hygiene.md)."""
import functools
import hashlib
import os
import subprocess
import sys
import unicodedata

COUNTED = ("it", "pt", "pt-pt", "ca", "nl", "uk")


def is_test(word):
    """A word is a test word as it is written or in small letters."""
    w = unicodedata.normalize("NFC", word)
    return any(int(hashlib.sha256(x.encode()).hexdigest(), 16) % 5 == 0 for x in {w, w.lower()})


# test words whose reading was seen or is listed by hand; they count in no locked score (docs/test-hygiene.md)
SEEN = {
    "pt": {"doze", "exceto", "melhor", "desde"},
    "pt-pt": {"doze", "exceto", "melhor", "desde", "david"},
    "ca": {"agost", "tothom"},
    "it": {"decima", "collega", "proroga", "scopo", "spera", "devono", "barzellette", "gliela", "gliene", "osano", "arlette", "paillette", "coglielo", "togliene", "svegliela", "pigliela", "castigliane", "fogliale", "gliali"},
    "ru": {"лени"},
    "uk": {"викликала", "використані", "виходити", "дихання", "користувач", "ніякого", "обладнання", "прийшло", "сайти", "сходити", "якраз",
           "байка", "вовк", "календар", "качка", "ключ", "курка", "ластівка", "муравель", "нитка", "образ", "свічка", "сіно", "хата", "щітка",
           "дорогу", "добру", "музики", "здорові", "старші", "волю", "замку", "сімей", "сільське", "військові", "радий", "хочеться", "правильно"},
    "pl": {"zignorować", "clić", "clę"},
    "da": {"aab", "baseballhold", "blinkede", "minogue", "og", "podcasten", "slugte", "slugten"},
    "sv": {"inuti", "kukeliku", "queen"},
}


def left_out(code, word):
    return word.lower() in SEEN.get(code, ())


def uncounted(word):
    """Is the word kept out of a table of counts? Test words are, but for the tables that ship (POLYG2P_COUNT=all, set by tools/count_tables.py)."""
    return os.environ.get("POLYG2P_COUNT") != "all" and is_test(word)


@functools.cache
def held_out(cli, code):
    """Is a score of this program on test words held out? It tells what its tables were counted from (data/counted_from.txt); one that cannot tell has seen them."""
    if code.split("-")[0] not in {c.split("-")[0] for c in COUNTED}:
        return True
    p = subprocess.run([cli, "--counted-from"], capture_output=True, text=True, stdin=subprocess.DEVNULL)
    kind, _, codes = p.stdout.strip().partition(": ")
    return p.returncode == 0 and kind == "held out" and (code if code in COUNTED else code.split("-")[0]) in codes.split()


def not_held_out(cli, code):
    return f"NOT held out: the tables of {cli} for {code} are counted from all words, test words included. Scores come from the program of tools/held_out_build.py"


def need_held_out(cli, code):
    """before a test split is read"""
    if not held_out(cli, code):
        sys.exit(not_held_out(cli, code))
