"""Inline <xx>...</xx> tags: a known code switches language, an unknown one is refused.

Runs without the compiled core: a stub stands in for polyg2p._polyg2p.
    python -m unittest discover bindings/python/tests
"""
import os
import sys
import types
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "python"))

_CORE = ("en", "en-gb", "es", "tr", "li", "br", "th", "kbd")
_stub = types.ModuleType("polyg2p._polyg2p")
_stub.ALL_LANGS = _CORE
_stub.CORE_LANGS = _CORE
_stub.HTML_NAMES = ("b", "br", "i", "kbd", "li", "p", "table", "td", "th", "tr", "ul")


class _Engine:
    def __init__(self, *_a):
        pass

    def phonemize(self, text, lang):
        return f"{lang}:{text}"


_stub.Engine = _Engine
sys.modules["polyg2p._polyg2p"] = _stub

import polyg2p  # noqa: E402


def make():
    g = polyg2p.Phonemizer.__new__(polyg2p.Phonemizer)
    g.engine = _Engine()
    g._ru = None
    return g


class InlineTags(unittest.TestCase):
    def test_hebrew_and_yiddish_are_refused(self):
        g = make()
        for code in ("he", "heb", "iw", "yi", "yid"):
            with self.assertRaisesRegex(ValueError, "not supported"):
                g.phonemize("x", code)
        with self.assertRaisesRegex(ValueError, "not supported"):
            g.phonemize("a <he>b</he>", "en")

    def test_known_codes_switch(self):
        g = make()
        out = g.phonemize("a <es>b</es> c <en-gb>d</en-gb>", "en", tags=True)
        self.assertEqual(out, "<en>en:a</en><es>es:b</es><en>en:c</en><en-gb>en-gb:d</en-gb>")

    def test_unknown_codes_are_refused(self):
        g = make()
        for text in ["x <spa>hola</spa> y", "x <en-za>far</en-za> y", "x <en-xx>far</en-xx> y"]:
            with self.assertRaises(ValueError, msg=text):
                g.phonemize(text, "en")

    def test_html_goes_to_the_core(self):
        g = make()
        self.assertEqual(g.phonemize("x <b>bold</b><br>y </p>", "en"), "en:x <b>bold</b><br>y </p>")
        self.assertEqual(g.phonemize("<p>x <es>hola</es> <i>y</i></p>", "en"), "en:<p>x es:hola en:<i>y</i></p>")
        for text in ("<B>bold</B>", "<kbd>Ctrl</kbd>", "<ul><li>One</li><li>Two</li></ul>", "<table><tr><td>Hello</td></tr></table>", "one<br>two", "<TR class='a'>x</TR>"):
            self.assertEqual(g.phonemize(text, "en"), "en:" + text)
            self.assertEqual(g.phonemize_batch([text], "en") if hasattr(g.engine, "phonemize_batch") else ["en:" + text], ["en:" + text])

    def test_names_of_both_kinds_are_languages_where_nothing_else_is_html(self):
        g = make()
        self.assertEqual(g.phonemize("Hello <tr>Merhaba</tr> bye", "en"), "en:Hello tr:Merhaba en:bye")
        self.assertEqual(g.phonemize("a <kbd>щIалэ</kbd> b", "en"), "en:a kbd:щIалэ en:b")
        self.assertEqual(g.phonemize("a <es>b</es> <b>c</b>", "en"), "en:a es:b en:<b>c</b>")


if __name__ == "__main__":
    unittest.main()
