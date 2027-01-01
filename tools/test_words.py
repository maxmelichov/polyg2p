"""The words that no table of this repository may be counted from: sha256(word) % 5 == 0 is the test part of every word list."""
import hashlib
import unicodedata


def is_test(word):
    """A word is a test word as it is written or in small letters."""
    w = unicodedata.normalize("NFC", word)
    return any(int(hashlib.sha256(x.encode()).hexdigest(), 16) % 5 == 0 for x in {w, w.lower()})


# test words whose reading was seen or is listed by hand; they count in no locked score (docs/test-hygiene.md)
SEEN = {
    "pt": {"doze", "exceto"},
    "pt-pt": {"doze", "exceto"},
    "ca": {"agost"},
    "it": {"decima", "collega"},
    "pl": {"zignorować"},
}


def left_out(code, word):
    return word.lower() in SEEN.get(code, ())
