#!/bin/sh
# Build the finished site into dist/public. Usage: scripts/build.sh <base path, the GitHub repo name>
set -eu
cd "$(dirname "$0")/.."
# dx keeps hashed files of earlier builds, and the service worker would make every phone download them.
rm -rf dist target/dx/aida-drinks/release/web/public
dx bundle --web --release --base-path "$1" --out-dir dist
python3 scripts/finish_build.py dist/public
