"""``python -m polyg2p fetch-ja [--data DIR] [--archive FILE]``: downloads the Japanese dictionary into the data directory."""

import argparse
import sys

from .japanese import fetch_japanese


def main() -> int:
    ap = argparse.ArgumentParser(prog="python -m polyg2p")
    sub = ap.add_subparsers(dest="command", required=True)
    f = sub.add_parser("fetch-ja", help="download the Open JTalk dictionary that Japanese needs (23 MB, modified BSD licence)")
    f.add_argument("--data", metavar="DIR", help="data directory (default: $POLYG2P_DATA, else the folder in the package)")
    f.add_argument("--archive", metavar="FILE", help="use this open_jtalk_dic_utf_8-1.11.tar.gz instead of downloading it")
    a = ap.parse_args()
    try:
        print(fetch_japanese(a.data, a.archive))
    except (RuntimeError, OSError) as e:
        print(f"polyg2p: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
