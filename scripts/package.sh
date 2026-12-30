#!/bin/sh
set -eu

target="$1"
package="casyopea-$target"
case "$target" in
  *windows*) binary=casyopea.exe archive="$package.zip" ;;
  *) binary=casyopea archive="$package.tar.gz" ;;
esac

RUSTFLAGS="-C target-feature=+crt-static" cargo build --locked --release --package casyopea --target "$target"
if grep -aqi vcruntime140 "target/$target/release/$binary"; then
  echo "$binary needs a DLL that Windows does not ship" >&2
  exit 1
fi

rm -rf target/dist "target/$package"
mkdir -p target/dist "target/$package"
cp "target/$target/release/$binary" LICENSE "target/$package/"
python scripts/third_party_licenses.py "$target" "target/$package/THIRD-PARTY-LICENSES.txt"

cd "target/$package"
case "$archive" in
  *.zip) 7z a "../dist/$archive" * ;;
  *) tar -czf "../dist/$archive" * ;;
esac
cd ../dist
sha256sum "$archive" > "$archive.sha256"
