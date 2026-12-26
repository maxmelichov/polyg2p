"""polyg2p: fast grapheme-to-phoneme for TTS, espeak-compatible IPA, Apache-2.0.

Every supported language runs in the Rust core. The wheel bundles the
English and Russian data; point ``POLYG2P_DATA`` (or ``data_dir``) at a
folder with the optional CC BY-SA lexicons for German, Italian and others.

Hebrew and Yiddish are not part of polyg2p: Hebrew goes through RenikudPlus and Yiddish through
its own engine. Asking for ``he`` or ``yi`` raises ``ValueError``.

    >>> from polyg2p import Phonemizer
    >>> g2p = Phonemizer()
    >>> g2p("I have read the record.", "en")
    'aɪ hæv ɹˈɛd ðə ɹˈɛkɚd.'

Output uses espeak-ng's symbols (NFD, with ``ʧ ʤ ʦ ʣ`` ligatures) and stays
inside the usual 256-symbol espeak phoneme vocabulary (see ``unknown_symbols``).
A voice trained on espeak-ng's own output needs ``ipa_to_raw_espeak``; how close the two are in
each language is in docs/espeak-compatibility.md.
"""

from __future__ import annotations

import os
import re
import threading
import warnings
from pathlib import Path
from typing import Callable, Optional

from ._polyg2p import ALL_LANGS, CORE_LANGS, HTML_NAMES, Engine
from .ipa import (
    IpaSymbol, ipa_decode, ipa_encode, ipa_normalize, ipa_parse, ipa_symbols, ipa_to_espeak_vocab, ipa_to_raw_espeak,
    ipa_tokenize, ipa_unknown,
)
from .japanese import fetch_japanese
from .vocab import unknown_symbols, VOCAB

__all__ = [
    "Phonemizer", "Engine", "unknown_symbols", "VOCAB", "SUPPORTED_LANGS", "default_data_dir", "fetch_japanese",
    "IpaSymbol", "ipa_symbols", "ipa_tokenize", "ipa_normalize", "ipa_to_espeak_vocab", "ipa_to_raw_espeak", "ipa_unknown", "ipa_parse", "ipa_encode", "ipa_decode",
]

SUPPORTED_LANGS = tuple(CORE_LANGS)
# codes that are refused on purpose, with the reason
_UNSUPPORTED = {
    "he": "Hebrew is not part of polyg2p, use RenikudPlus",
    "yi": "Yiddish is not part of polyg2p, use its own engine (phonikud-yi)",
}
_ALIASES = {
    "ge": "de", "en-us": "en", "eng": "en", "heb": "he", "iw": "he", "he-il": "he", "hep": "he", "rus": "ru", "yid": "yi", "ji": "yi",
    # Windows has no file con.rules
    "con": "con-new",
    # English accents: the aliases the Rust core accepts
    "en-uk": "en-gb", "en-gb-x-rp": "en-gb", "en-gb-scotland": "en-sc", "en-scotland": "en-sc",
    # Amharic: the codes Lang::parse accepts (am_ET arrives here as am-et)
    "amh": "am", "am-et": "am",
    # Tigrinya: the codes Lang::parse accepts
    "tir": "ti", "ti-er": "ti", "ti-et": "ti",
    # Mandarin and Cantonese: the codes Lang::parse accepts
    "cmn": "zh", "zho": "zh", "chi": "zh", "zh-cn": "zh", "zh-hans": "zh", "zh-hant": "zh", "zh-sg": "zh", "cmn-tw": "zh-tw",
    "zh-hk": "yue", "zh-mo": "yue", "zh-yue": "yue", "yue-hk": "yue", "yue-hant": "yue", "yue-hans": "yue",
}
# language codes may carry a region: <en-gb>…</en-gb>, <es-419>…</es-419>
_INLINE = re.compile(r"<(\w+(?:[-_]\w+)*)>(.*?)</\1>", re.DOTALL)
_TAG = re.compile(r"</?(\w+(?:[-_]\w+)*)>")
_HTML = frozenset(HTML_NAMES)
_HTML_TAG = re.compile(r"<(/?)(%s)(?=[\s/>])([^<>]*)>" % "|".join(sorted(_HTML)), re.IGNORECASE)
# names of both kinds: tr is Turkish and a row of a table
_BOTH = _HTML & frozenset(CORE_LANGS)


def _is_html(text: str) -> bool:
    """Are the tags of ``text`` that may be HTML (`<tr>`, `<li>`, `<br>`) HTML? They are, unless each is closed by its name, without an
    attribute, and no other element of HTML stands in the text. The core has the same rule (``language_tags`` of clean.rs)."""
    open_name = None
    for m in _HTML_TAG.finditer(text):
        close, name, rest = m[1], m[2].lower(), m[3]
        if rest or name not in _BOTH or bool(close) != (open_name is not None) or close and name != open_name:
            return True
        open_name = None if close else name
    return open_name is not None


def _spans(text: str):
    """The ``<xx>…</xx>`` spans that switch the language. HTML is left to the core."""
    html = _is_html(text)
    at = 0
    while m := _INLINE.search(text, at):
        name = m[1].lower()
        # (Kabardian and Tatar are written in Cyrillic: <kbd>Ctrl</kbd> is a key)
        if name in _HTML and (html or name not in _BOTH or name in ("kbd", "tt") and m[2].isascii()):
            at = m.start() + 1
            continue
        yield m
        at = m.end()


def default_data_dir() -> Optional[Path]:
    """$POLYG2P_DATA, else the data folder shipped inside the wheel."""
    env = os.environ.get("POLYG2P_DATA")
    if env:
        return Path(env)
    p = Path(__file__).with_name("data")
    return p if p.is_dir() else None


def norm_lang(lang: str) -> str:
    """Lower-case code with "-" as the separator (en_GB -> en-gb), aliases resolved."""
    lang = lang.strip().lower().replace("_", "-")
    return _ALIASES.get(lang, lang)


class Phonemizer:
    """Multilingual phonemizer.

    Args:
        data_dir: folder with lexicon/model files for the Rust core (default: shipped data).
        russian: optional callable text -> IPA overriding the built-in Russian path.
    """

    def __init__(
        self,
        data_dir: Optional[os.PathLike] = None,
        russian: Optional[Callable[[str], str]] = None,
    ):
        d = Path(data_dir) if data_dir else default_data_dir()
        self.engine = Engine(str(d) if d else None)
        self._ru = russian
        self._lock = threading.Lock()

    # ------------------------------------------------------------ backends
    def _russian(self, text: str) -> str:
        if self._ru is not None:
            return self._ru(text)
        if "ru" in CORE_LANGS:
            return self.engine.phonemize(text, "ru")
        raise RuntimeError("this build has no Russian core; pass russian=callable")

    # ------------------------------------------------------------ API
    def phonemize_segment(self, text: str, lang: str) -> str:
        lang = norm_lang(lang)
        text = _TAG.sub(lambda m: m[0] if m[1].lower() in _HTML else "", text).strip()
        if not text:
            return ""
        if lang in _UNSUPPORTED:
            raise ValueError(f"not supported: {_UNSUPPORTED[lang]}")
        if lang == "ru":
            return self._russian(text)
        if lang in CORE_LANGS:
            self._name_unread([text], lang)
            return self.engine.phonemize(text, lang)
        raise ValueError(f"unsupported language: {lang} (supported: {', '.join(SUPPORTED_LANGS)})")

    def phonemize(self, text: str, lang: str = "en", tags: bool = False) -> str:
        """Phonemize ``text``. Inline ``<xx>…</xx>`` spans switch language.

        With ``tags=True`` each segment is wrapped as ``<lang>…</lang>``.
        """
        lang = norm_lang(lang)
        pieces: list[tuple[str, str]] = []
        last = 0
        for m in _spans(text):
            if m.start() > last:
                pieces.append((lang, text[last:m.start()]))
            pieces.append((norm_lang(m.group(1)), m.group(2)))
            last = m.end()
        if last < len(text):
            pieces.append((lang, text[last:]))
        out = []
        for lg, seg in pieces:
            ph = self.phonemize_segment(seg, lg)
            if ph:
                out.append(f"<{lg}>{ph}</{lg}>" if tags else ph)
        return "".join(out) if tags else " ".join(out)

    __call__ = phonemize

    def readings(self, text: str, lang: str) -> list[tuple[int, str]]:
        """Context readings of the polyphonic characters of ``text`` (``zh``: pinyin with tone digit, ``yue``:
        Jyutping, ``ja``: katakana) as ``(character index, reading)``, from ``<lang>-poly.g2p`` in the data
        directory. Empty when that file is missing. No other language has a readings model."""
        return self.engine.readings(text, lang)

    def unread(self, text: str, lang: str) -> str:
        """Chinese characters of ``text`` that Hakka (``hak``) or Eastern Min (``cdo``) has no reading for; ``phonemize`` leaves them out."""
        return self.engine.unread(text, norm_lang(lang))

    def _name_unread(self, texts: list[str], lang: str) -> None:
        if lang in ("hak", "cdo"):
            left = "".join(dict.fromkeys("".join(self.engine.unread(t, lang) for t in texts)))
            if left:
                warnings.warn(f"characters without a reading in {lang}, left out: {left}", stacklevel=3)

    def phonemize_batch(self, texts: list[str], lang: str = "en") -> list[str]:
        lang = norm_lang(lang)
        if lang in CORE_LANGS and not any(next(_spans(t), None) for t in texts):
            self._name_unread(texts, lang)
            return self.engine.phonemize_batch(texts, lang)
        return [self.phonemize(t, lang) for t in texts]
