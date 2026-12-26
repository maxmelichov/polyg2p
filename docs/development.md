# Development

Build and install a local checkout:

```console
uv venv && uv pip install ./bindings/python
cargo test --release
```

```
src/              Rust core: one file per language, lexicon store, transformer, numbers, normalization
bindings/python/  pyo3 extension and the Python router
data/             small tables compiled into the crate
tools/            data build, training, evaluation and benchmark scripts
docs/             benchmarks, Russian, adding a language
```

To add a language, follow [docs/adding-a-language.md](adding-a-language.md).
Measure every change with `uv run tools/eval_acc.py`, on the frequent list and
with `--all`, before keeping it.

Pull requests are to be tested on GitHub; the first run is still to come (`.github/workflows/ci.yml`): the Rust tests, the distance to espeak-ng, and a wheel for each [platform](platforms.md).

`bindings/python/README.md` is a copy of `README.md` for PyPI: copy it again after a change (links in it are absolute).

No release before that workflow has passed once. To release, remove the paragraph on version 0.1.0 from both READMEs (the workflow stops while it is there), set the same version in `Cargo.toml`, `bindings/python/Cargo.toml` and `bindings/python/pyproject.toml`, and publish a GitHub release with the tag
`v` + version. `.github/workflows/release.yml` builds the wheels and the source package and uploads them to PyPI by
[trusted publishing](https://docs.pypi.org/trusted-publishers/), without a token. The project on PyPI has to name this repository, that workflow and the environment `pypi` once.
