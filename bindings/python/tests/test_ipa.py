"""The IPA functions through the compiled core.

Skipped when the extension is not built (maturin develop --release).
    python -m unittest discover bindings/python/tests
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "python"))

try:
    from polyg2p import _polyg2p
except ImportError:  # extension not built
    _polyg2p = None


@unittest.skipIf(_polyg2p is None or not hasattr(_polyg2p, "ipa_symbols"), "compiled core not available")
class Ipa(unittest.TestCase):
    def test_symbols(self):
        from polyg2p import CORE_LANGS, VOCAB, ipa_symbols  # noqa: F401
        from polyg2p.vocab import CONTROL

        rows = ipa_symbols()
        self.assertGreater(len(rows), 750)
        self.assertEqual(rows[0][:3], (4, "p", "consonant"))
        for r in rows:
            self.assertLessEqual(set(r.espeak), VOCAB - CONTROL, r)
            self.assertEqual(r.in_espeak_vocab, r.symbol in VOCAB - CONTROL, r)

    def test_functions(self):
        import polyg2p as p

        self.assertEqual(p.ipa_normalize("t'a:"), "tʼaː")
        self.assertEqual([t for t, _ in p.ipa_tokenize("ˈt͡ʃʰaːⁿda˥")], ["ˈ", "t͡ʃʰ", "aː", "ⁿd", "a", "˥"])
        self.assertEqual(p.ipa_to_espeak_vocab("t͡ʃʰaːⁿda˥"), "ʧʰaːnda˥")
        self.assertEqual(p.unknown_symbols(p.ipa_to_espeak_vocab("𝼄ʼ ᶑ ŋ̊ǃʰ a᷄")), [])
        self.assertEqual(p.ipa_unknown("aжω"), [("ж", None), ("ω", "ʊ")])
        self.assertEqual(p.ipa_parse("kʷʼ"), ("consonant", "labialized voiceless velar ejective plosive"))
        with self.assertRaises(ValueError):
            p.ipa_parse("ta")
        self.assertEqual(p.ipa_decode(p.ipa_encode("ʧa")), "t͡ʃa")
        self.assertEqual(p.ipa_encode("ж"), [1])


if __name__ == "__main__":
    unittest.main()
