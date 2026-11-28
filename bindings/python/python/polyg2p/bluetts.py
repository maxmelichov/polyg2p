"""Drop-in replacement for BlueTTS's ``TextProcessor`` for the non-Hebrew languages.

    from polyg2p.bluetts import TextProcessor        # polyg2p, no espeak

Inline ``<xx>…</xx>`` spans are honoured and the result is re-wrapped in ``<lang>…</lang>`` tags so
BlueTTS's ``UnicodeProcessor`` can route segments as before. Hebrew and Yiddish are not part of polyg2p:
a ``he`` or ``yi`` segment raises ``ValueError``; phonemize those with RenikudPlus / their own engine.
"""

from __future__ import annotations

from . import Phonemizer


class TextProcessor:
    def __init__(self, data_dir=None):
        self._p = Phonemizer(data_dir=data_dir)

    def _phonemize_segment(self, content: str, lang: str) -> str:
        return self._p.phonemize_segment(content, lang)

    def phonemize(self, text: str, lang: str = "en") -> str:
        return self._p.phonemize(text, lang, tags=True)
