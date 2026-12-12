#!/bin/sh
# Fetches the pinned library releases from the npm registry, refuses a tarball whose
# SHA-1 differs from the registry's `dist.shasum` recorded below, and copies the files
# each example loads into <example>/vendor/. three.module.js and three.core.js alone
# are 2 MB, so the libraries are fetched rather than committed.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# fetch <package> <version> <sha1>: leaves the package in $work/<package>/package/
fetch() {
  mkdir -p "$work/$1"
  tarball=$(cd "$work/$1" && npm pack --silent --registry https://registry.npmjs.org/ "$1@$2")
  set -- "$1" "$2" "$3" "$(shasum -a 1 "$work/$1/$tarball")"
  if [ "${4%% *}" != "$3" ]; then
    echo "fetch-libs: $1@$2 has SHA-1 ${4%% *}, expected $3" >&2
    exit 1
  fi
  tar -xzf "$work/$1/$tarball" -C "$work/$1"
  echo "fetch-libs: $1@$2 sha1 $3 ok"
}

# copy <example> <package> <file>...: files relative to the package root
copy() {
  example=$1 pkg=$2
  shift 2
  mkdir -p "$here/$example/vendor"
  for f in "$@"; do cp "$work/$pkg/package/$f" "$here/$example/vendor/"; done
}

fetch three 0.187.0 face29ee2de9bcc31a1b573a76f224e35e0b2894
copy three three build/three.module.js build/three.core.js

fetch gsap 3.15.1 593af220d8bec874b30c4f4b2f459057bf6fe5a1
copy gsap gsap dist/gsap.min.js

fetch reveal.js 6.0.2 4249dcbb9b98417c341b9b8af4ddee91e152b0e4
copy reveal reveal.js dist/reveal.js dist/reveal.css
