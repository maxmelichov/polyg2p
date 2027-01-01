# Development

Build and install a local checkout:

```console
uv venv && uv pip install ./bindings/python
cargo test --release
```

```
src/              Rust core: one file per language, lexicon store, transformer, numbers, normalization
bindings/python/  pyo3 extension and the Python router
data/             tables compiled into the crate; data/rules has the rule files
tools/            the comparison with espeak-ng
docs/             this documentation
```

To add a language, follow [adding a language](adding-a-language.md).

`.github/workflows/ci.yml` is written to run for every pull request: the Rust tests, the distance to espeak-ng, and a wheel for each [platform](platforms.md).

`bindings/python/README.md` is a copy of `README.md` for PyPI, and the folder `bindings/python/python/polyg2p/data/licenses` one of `licenses`: copy them again after a change (links in the README are absolute).

To release, set the same version in `Cargo.toml`, `bindings/python/Cargo.toml`
and `bindings/python/pyproject.toml`, and then either publish a GitHub release with the tag `v` + version, for which `.github/workflows/release.yml` builds the wheels and the source package and uploads
them to PyPI by [trusted publishing](https://docs.pypi.org/trusted-publishers/), or, where GitHub Actions is not available, build them by hand with `maturin build --release` and
`maturin sdist` in `bindings/python` and upload them with `twine`.
