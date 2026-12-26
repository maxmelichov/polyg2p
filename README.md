# polyg2p

[![PyPI](https://img.shields.io/pypi/v/polyg2p)](https://pypi.org/project/polyg2p/)
[![Python](https://img.shields.io/pypi/pyversions/polyg2p)](https://pypi.org/project/polyg2p/)
[![CI](https://github.com/maxmelichov/polyg2p/actions/workflows/ci.yml/badge.svg)](https://github.com/maxmelichov/polyg2p/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/maxmelichov/polyg2p)](https://github.com/maxmelichov/polyg2p/blob/main/LICENSE)

polyg2p turns text into phonemes (IPA) for speech synthesis. It is written in Rust, with a Python package and a command line tool.

- More than 1,600 languages, varieties and scripts. 75 have their own Rust code, and 64 of them are measured against other systems; most of the others follow a published description of the
  spelling and nobody has checked them ([languages, accuracy and speed](https://github.com/maxmelichov/polyg2p/blob/main/docs/built-in-languages.md)).
- In most languages numbers, dates, units and abbreviations are read out
  ([which](https://github.com/maxmelichov/polyg2p/blob/main/docs/text-normalization.md)), and in the larger ones the sentence decides between two readings of a word.
- The symbols are those of espeak-ng, but the phonemes are not always the same. Before you switch a voice that was trained on espeak-ng, look up your language in
  [compatibility](https://github.com/maxmelichov/polyg2p/blob/main/docs/espeak-compatibility.md).

## Install

```console
pip install polyg2p
```

PyPI still has version 0.1.0. This page describes 0.3.0: until it is released, install from GitHub with a [Rust toolchain](https://rustup.rs):

```console
pip install "git+https://github.com/maxmelichov/polyg2p#subdirectory=bindings/python"
```

## Usage

```python
from polyg2p import Phonemizer

g2p = Phonemizer()
g2p("I have read the record, and I will record it again.", "en")
# 'aɪ hæv ɹˈɛd ðə ɹˈɛkɚd, ænd aɪ wɪl ɹᵻkˈɔːɹd ɪt ɐɡˈɛn.'
g2p("Die Bundesregierung hat am 3. Oktober entschieden.", "de")
# 'diː bˈʊndəsreːɡˌiːrʊŋ hat am dɾˈɪtən ɔktˈoːbɜ ɛnʧˈiːdən.'
g2p("Hello <es>hola amigo</es> world", "en")
# 'həlˈoʊ ˈola amˈiɣo wˈɜːld'
```

Japanese needs a dictionary that is not in the package, and Hebrew and Yiddish are not supported. The
[documentation](https://github.com/maxmelichov/polyg2p/blob/main/docs/README.md) has the rest: command line, Rust, platforms, data files, benchmarks, development.

## License

Apache-2.0, with no code or data from espeak-ng. The bundled data has its own licences, all listed in
[NOTICE](https://github.com/maxmelichov/polyg2p/blob/main/NOTICE): keep that file when you redistribute the package
([details](https://github.com/maxmelichov/polyg2p/blob/main/docs/licensing.md)).
