"""The Japanese dictionary: ``python -m polyg2p fetch-ja`` or :func:`fetch_japanese`.

Japanese needs the Open JTalk dictionary (``open_jtalk_dic_utf_8-1.11``, NAIST-jdic with Open JTalk's additions, modified
BSD licence), which is too large for the wheel. Nothing is downloaded until one of the two is called.
"""

from __future__ import annotations

import hashlib
import http.client
import os
import shutil
import tarfile
import tempfile
import urllib.request
import zlib
from pathlib import Path
from typing import Optional

# the release of the Open JTalk project, and the copy in the r9y9/open_jtalk release: other archives, the same files
SOURCES = (
    (
        "https://downloads.sourceforge.net/project/open-jtalk/Dictionary/open_jtalk_dic-1.11/open_jtalk_dic_utf_8-1.11.tar.gz",
        "33e9cd251bc41aa2bd7ca36f57abbf61eae3543ca25ca892ae345e394cb10549",
    ),
    (
        "https://github.com/r9y9/open_jtalk/releases/download/v1.11.1/open_jtalk_dic_utf_8-1.11.tar.gz",
        "fe6ba0e43542cef98339abdffd903e062008ea170b04e7e2a35da805902f382a",
    ),
)
# the files the engine reads and the licence, which has to stay with them
FILES = {
    "sys.dic": "ca57d9029691a70a5dfb99afc2844180256161d7130da65b1a867510e129b9a6",
    "unk.dic": "ce97851ecda075914fa3ffe7294a1ab34ee4f6d56ba6bf9197d74143b5dffbfe",
    "matrix.bin": "62fd16b4f64c851d5dc352ef0d5740c5fc83ddc7c203b2b0b1fc5271969a14ce",
    "char.bin": "888ee94c5a8a7a26d24ab3f1b7155441351954fd51ea06b4a2f78bd742492b2f",
    "COPYING": "f4eca42ebd930e2c6e57fca58319d989bebcd1510cb7714b149c50f5425135ea",
}


def _sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def _complete(folder: Path) -> bool:
    return all((folder / n).is_file() and _sha256(folder / n) == s for n, s in FILES.items())


def _download(target: Path, timeout: float) -> None:
    errors = []
    for url, digest in SOURCES:
        try:
            with urllib.request.urlopen(url, timeout=timeout) as r, open(target, "wb") as f:
                shutil.copyfileobj(r, f)
        except (OSError, http.client.HTTPException) as e:
            errors.append(f"{url}: {e}")
            continue
        got = _sha256(target)
        if got == digest:
            return
        errors.append(f"{url}: sha256 is {got}, expected {digest}")
    raise RuntimeError("the Japanese dictionary could not be downloaded\n  " + "\n  ".join(errors))


def fetch_japanese(data_dir: Optional[os.PathLike] = None, archive: Optional[os.PathLike] = None, timeout: float = 60) -> Path:
    """Downloads the Open JTalk dictionary (23 MB, 107 MB unpacked) into ``data_dir``/``ja-dic`` and returns that folder.

    ``data_dir`` is the data folder of the ``Phonemizer`` (default: ``$POLYG2P_DATA``, else the folder in the package).
    ``archive`` is a copy of the ``.tar.gz`` that is already on disk; nothing is downloaded then. The archive and every file
    are checked against their sha256, and a complete dictionary that is already there is left alone. Create the
    ``Phonemizer`` after the call: one that has already looked for the dictionary does not look again.
    """
    from . import default_data_dir

    base = Path(data_dir) if data_dir is not None else default_data_dir()
    if base is None:
        raise RuntimeError("no data directory: pass data_dir or set POLYG2P_DATA")
    dest = base / "ja-dic"
    if _complete(dest):
        return dest
    base.mkdir(parents=True, exist_ok=True)
    try:
        tmp = Path(tempfile.mkdtemp(prefix=".ja-dic-", dir=base))
    except OSError as e:
        raise RuntimeError(f"{base} is not writable ({e}); pass another data_dir and set POLYG2P_DATA to it") from e
    try:
        tar_path = Path(archive) if archive is not None else tmp / "dic.tar.gz"
        if archive is None:
            _download(tar_path, timeout)
        new = tmp / "ja-dic"
        new.mkdir()
        try:
            with tarfile.open(tar_path, "r:gz") as tar:
                for m in tar:
                    # only the files named above, whatever path the archive gives them
                    name = m.name.rsplit("/", 1)[-1]
                    if name in FILES and m.isfile():
                        with tar.extractfile(m) as src, open(new / name, "wb") as out:
                            shutil.copyfileobj(src, out)
        except (tarfile.TarError, EOFError, zlib.error) as e:
            raise RuntimeError(f"{tar_path.name}: not a complete .tar.gz ({e})") from e
        wrong = [n for n, s in FILES.items() if not (new / n).is_file() or _sha256(new / n) != s]
        if wrong:
            raise RuntimeError(f"{tar_path.name}: not open_jtalk_dic_utf_8-1.11, wrong or missing: {', '.join(wrong)}")
        if dest.exists():
            dest.rename(tmp / "old")
        new.rename(dest)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    return dest
