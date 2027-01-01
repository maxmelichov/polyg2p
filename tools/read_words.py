"""The frequent words that a lexicon does not have, most frequent first: the input of `read_table`, which makes `da-read.lex` and `sv-read.lex`.

Counts: the one-word lists (ngram1-1.frk) of NST N-gram, Språkbanken at the National Library of Norway, "CC Zero (public domain)":
Danish news text https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-28/ and Swedish https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-11/

sha256 of the files used: da cfaf04e629ea631fd44df7d571b4bf26b1b5a19174337e8c3edf76a72d087507, sv 4d21120ac193f92098ee5bcd9542e01f52a0006180e4d328aa9e385d07af4dd6

usage: uv run --no-project python tools/read_words.py ngram1-1.frk LEXICON.tsv COUNT | target/release/read_table CODE.g2p LEXICON.lex CODE-read.lex"""
import collections
import sys


def main():
    listed = {line.split("\t")[0].lower() for line in open(sys.argv[2], encoding="utf8")}
    count = collections.Counter()
    for line in open(sys.argv[1], encoding="latin-1"):
        n, _, token = line.strip().partition(" ")
        for w in token.lower().split("-"):
            if 2 < len(w) <= 48 and w.isalpha() and w not in listed:
                count[w] += int(n)
    for w, _ in sorted(count.items(), key=lambda x: (-x[1], x[0]))[: int(sys.argv[3])]:
        print(w)


if __name__ == "__main__":
    main()
