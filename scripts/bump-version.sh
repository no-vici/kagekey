#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "Usage: $0 <version> (e.g. 0.1.2)" >&2
  exit 1
fi

VERSION="${1#v}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

sed -i "0,/^version = \".*\"/s//version = \"${VERSION}\"/" Cargo.toml
if [[ -f PKGBUILD ]]; then
  sed -i "s/^pkgver=.*/pkgver=${VERSION}/" PKGBUILD
fi
if [[ -f Casks/kagekey.rb ]]; then
  sed -i "s/version \".*\"/version \"${VERSION}\"/" Casks/kagekey.rb
fi

echo "Updated version to ${VERSION} in Cargo.toml, PKGBUILD, and Casks/kagekey.rb (if present)."
