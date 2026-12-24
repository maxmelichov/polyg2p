# /// script
# requires-python = ">=3.10"
# dependencies = ["pyarrow"]
# ///
"""Tajik: the words of web text with their counts, for tools/prs_words.py.

In:  parts of HPLT 2.0 "cleaned", tgk_Cyrl (packaging CC0-1.0, https://huggingface.co/datasets/HPLT/HPLT2.0_cleaned, tgk_Cyrl/train-0000N-of-00019.parquet;
     the lists of this package were made from parts 0 to 3 of revision d1324a5). Pages of wikis and pages with the Uzbek letter ў are left out.
Out: word, tab, count; words seen five times and more.

usage: uv run tools/tg_words.py OUT.tsv PART.parquet...
"""
import collections
import multiprocessing as mp
import re
import sys

import pyarrow.parquet as pq

WORD = re.compile(r"[^\W\d_]+")
TAJIK = re.compile("[а-яёғӣқӯҳҷ]+")


def count(job):
    part, group = job
    rows = pq.ParquetFile(part).read_row_group(group, columns=["text", "u"])
    c = collections.Counter()
    for text, url in zip(rows["text"].to_pylist(), rows["u"].to_pylist()):
        if "wiki" not in url and "ў" not in text.lower():
            c.update(WORD.findall(text.lower()))
    return c


def main():
    jobs = [(p, g) for p in sys.argv[2:] for g in range(pq.ParquetFile(p).num_row_groups)]
    total = collections.Counter()
    with mp.Pool(8) as pool:
        for c in pool.imap_unordered(count, jobs):
            total.update(c)
    with open(sys.argv[1], "w", encoding="utf8") as f:
        f.writelines(f"{w}\t{n}\n" for w, n in sorted(total.items(), key=lambda x: (-x[1], x[0])) if n > 4 and TAJIK.fullmatch(w))


if __name__ == "__main__":
    main()
