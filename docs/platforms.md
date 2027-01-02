# Platforms

| System | Processor | The workflow builds a wheel |
|---|---|---|
| Linux, glibc 2.17 or newer | x86_64, arm64 | yes |
| Linux, musl (Alpine) | x86_64, arm64 | yes |
| macOS 11 or newer | arm64 | yes |
| macOS 10.12 or newer | x86_64 | yes |
| Windows | x86_64, arm64 | yes |

**What is tested.** Version 0.4.5 has been tested on macOS for arm64 (an Apple M5) and on Linux for arm64 (glibc 2.17, in a container): the Rust tests, and the
wheel with `bindings/python/tests/smoke.py` on Python 3.9 and 3.14; on macOS the source package too. For Linux x86_64 only the wheel was tested, on an emulated
processor. Nothing else in the table has been tested: it is what the workflow for the wheels (`.github/workflows/wheels.yml`) is written to build, install and
try on each system, and that workflow has not run yet.

**Python.** One wheel serves CPython 3.9 and newer (`abi3-py39`). The smoke test was run on 3.9 and 3.14. PyPy and the free-threaded builds have no wheel.

**From source.** Everything else, 32-bit systems too, needs a Rust toolchain of 1.88 or newer ([rustup](https://rustup.rs)) and is not tested:

```console
uv pip install "git+https://github.com/maxmelichov/polyg2p#subdirectory=bindings/python"
```

## Differences between processors

The rules and the word lists give the same phonemes everywhere. The neural models (Russian, Lithuanian, Persian, Urdu, Arabic, English homographs) may differ in a few sentences:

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

The small networks that read words outside the lists (Danish, Swedish, English and others) multiply and add in one rounding on arm64 and on
x86_64 with AVX2 and FMA. Every other target rounds twice: older x86_64 processors, 32-bit x86 and ARM, and WebAssembly. A rare word may be read
differently there.
