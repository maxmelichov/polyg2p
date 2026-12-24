"""polyg2p.fetch_japanese without the network and without the compiled core: a small archive stands for the dictionary.
    python -m unittest discover bindings/python/tests
"""
import hashlib
import http.client
import io
import os
import sys
import tarfile
import tempfile
import types
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "python"))

if "polyg2p._polyg2p" not in sys.modules:
    _stub = types.ModuleType("polyg2p._polyg2p")
    _stub.ALL_LANGS = _stub.CORE_LANGS = ("en",)
    _stub.HTML_NAMES = ("b", "br")
    _stub.Engine = type("Engine", (), {"__init__": lambda self, *a: None})
    sys.modules["polyg2p._polyg2p"] = _stub

from polyg2p import japanese  # noqa: E402

CONTENT = {n: f"content of {n}".encode() for n in japanese.FILES}
DIGESTS = {n: hashlib.sha256(b).hexdigest() for n, b in CONTENT.items()}


def archive(path, content, top="open_jtalk_dic_utf_8-1.11"):
    with tarfile.open(path, "w:gz") as t:
        for n, b in content.items():
            i = tarfile.TarInfo(f"{top}/{n}")
            i.size = len(b)
            t.addfile(i, io.BytesIO(b))


@mock.patch.object(japanese, "FILES", DIGESTS)
class Fetch(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.base = Path(self.dir.name)
        self.tar = self.base / "a.tar.gz"
        self.data = self.base / "data"

    def tearDown(self):
        self.dir.cleanup()

    def test_unpacks_only_the_files_of_the_dictionary(self):
        archive(self.tar, {**CONTENT, "left-id.def": b"x", "../evil": b"x"})
        out = japanese.fetch_japanese(self.data, self.tar)
        self.assertEqual(out, self.data / "ja-dic")
        self.assertEqual({p.name: p.read_bytes() for p in out.iterdir()}, CONTENT)
        self.assertEqual([p.name for p in self.data.iterdir()], ["ja-dic"])

    def test_wrong_file_is_refused_and_nothing_is_left(self):
        archive(self.tar, {**CONTENT, "sys.dic": b"other"})
        with self.assertRaisesRegex(RuntimeError, "sys.dic"):
            japanese.fetch_japanese(self.data, self.tar)
        self.assertEqual(list(self.data.iterdir()), [])

    def test_complete_dictionary_is_left_alone_and_a_damaged_one_replaced(self):
        archive(self.tar, CONTENT)
        out = japanese.fetch_japanese(self.data, self.tar)
        self.tar.unlink()
        self.assertEqual(japanese.fetch_japanese(self.data, self.tar), out)
        archive(self.tar, CONTENT)
        (out / "sys.dic").write_bytes(b"cut")
        japanese.fetch_japanese(self.data, self.tar)
        self.assertEqual((out / "sys.dic").read_bytes(), CONTENT["sys.dic"])

    def test_download_checks_the_archive_and_tries_the_next_source(self):
        archive(self.tar, CONTENT)
        good = hashlib.sha256(self.tar.read_bytes()).hexdigest()
        bad = self.base / "b.tar.gz"
        bad.write_bytes(b"not it")
        with mock.patch.object(japanese, "SOURCES", ((bad.as_uri(), good), (self.tar.as_uri(), good))):
            self.assertTrue((japanese.fetch_japanese(self.data) / "COPYING").is_file())
        with mock.patch.object(japanese, "SOURCES", ((bad.as_uri(), good),)):
            with self.assertRaisesRegex(RuntimeError, "sha256"):
                japanese.fetch_japanese(self.base / "other")

    def test_a_file_that_is_no_archive_and_a_cut_download_are_named(self):
        self.tar.write_text("notes")
        with self.assertRaisesRegex(RuntimeError, "not a complete"):
            japanese.fetch_japanese(self.data, self.tar)
        self.assertEqual(list(self.data.iterdir()), [])
        archive(self.tar, CONTENT)
        self.tar.write_bytes(self.tar.read_bytes()[:-20])
        with self.assertRaises(RuntimeError):
            japanese.fetch_japanese(self.data, self.tar)
        with mock.patch.object(japanese.urllib.request, "urlopen", side_effect=http.client.IncompleteRead(b"")):
            with self.assertRaisesRegex(RuntimeError, "could not be downloaded"):
                japanese.fetch_japanese(self.data)


if __name__ == "__main__":
    unittest.main()
