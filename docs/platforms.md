# Platforms

| System | Processor | Wheel | Tested |
|---|---|---|---|
| Linux, glibc 2.17 or newer | x86_64, arm64 | yes | yes |
| Linux, musl (Alpine) | x86_64, arm64 | yes | yes |
| macOS 11 or newer | arm64 | yes | yes |
| macOS 10.12 or newer | x86_64 | yes | yes |
| Windows | x86_64, arm64 | yes | yes |

"Tested" means that GitHub builds the wheel for every pull request, installs it on one version of that system (macOS 15, Windows 11 or Server 2025, Ubuntu 24.04, Alpine) and runs `bindings/python/tests/smoke.py` (`.github/workflows/wheels.yml`). The Rust tests run on
Linux x86_64.

Version 0.1.0 on PyPI has fewer wheels: Linux (glibc) and macOS on x86_64 and arm64, and Windows on x86_64.

**Python.** One wheel serves CPython 3.9 and newer (`abi3-py39`). The smoke test runs on 3.9 and 3.14; on Windows for arm64 on 3.11 and 3.14, and on Alpine on 3.13. PyPy and the free-threaded builds have no wheel.

**From source.** Everything else, 32-bit systems too, needs a Rust toolchain of 1.88 or newer ([rustup](https://rustup.rs)) and is not tested:

```console
uv pip install "git+https://github.com/maxmelichov/polyg2p#subdirectory=bindings/python"
```

## Differences between processors

The rules and the word lists give the same phonemes everywhere. The neural models (Russian, Persian, Urdu, Arabic, English homographs) may differ in a few sentences:

On aarch64 CPUs with the dot-product extension the neural models use an int8 kernel; `POLYG2P_INT8=0` forces f32.

The aarch64 kernels (NEON f32 tiles and the int8 `sdot` kernel) round
differently from x86_64, so a default arm64 build phonemizes a few sentences
differently (42 of 200,000 Russian Tatoeba sentences).
Build with `RUSTFLAGS="--cfg polyg2p_portable"` to turn them off and get output
identical to x86_64 on every platform. Russian then runs about 2.5× slower on
arm64:

```console
cd bindings/python && RUSTFLAGS="--cfg polyg2p_portable" maturin build --release -o ../../dist
```

The flag has no effect on other architectures.
