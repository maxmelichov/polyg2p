#!/bin/sh
# Install the polyg2p wheel from <wheel dir> into a fresh venv per Python version and run
# smoke.py without data and with the public data folder.
# usage: run.sh <wheel dir> <data dir>     env: SMOKE_PYTHONS (default "3.9 3.12")
set -eu
here=$(cd "$(dirname "$0")" && pwd)
wheels=$1
data=$2
for py in ${SMOKE_PYTHONS:-3.9 3.12}; do
  venv="$PWD/.smoke-venv-$py"
  uv venv -q --python "$py" "$venv"
  uv pip install -q --python "$venv" --no-index --no-deps --only-binary :all: --find-links "$wheels" polyg2p
  if [ -x "$venv/bin/python" ]; then pybin="$venv/bin/python"; else pybin="$venv/Scripts/python.exe"; fi
  "$pybin" -I -c "import sys, platform; print(sys.version.split()[0], platform.platform(), platform.machine())"
  # CC BY-SA lexicons must never be packaged: a release wheel has no data folder.
  "$pybin" -I -c "import glob, sys, zipfile
for w in glob.glob(sys.argv[1] + '/*.whl'):
    names = zipfile.ZipFile(w).namelist()
    print(w, len(names), 'files')
    assert not [n for n in names if n.startswith('polyg2p/data/')], w + ' contains polyg2p/data/'" "$wheels"
  "$pybin" -I "$here/smoke.py" - "$here/expected-nodata.tsv"
  "$pybin" -I "$here/smoke.py" "$data" "$here/expected-pubdata.tsv"
done
