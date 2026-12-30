#!/bin/sh
set -eu

repository="jaoangeloni/casyopea"
version="${CASYOPEA_VERSION:-latest}"
folder="${CASYOPEA_INSTALL_DIR:-$HOME/.local/bin}"

fail() {
  echo "casyopea: $*" >&2
  exit 1
}

[ "$(uname -s)" = Linux ] || fail "this script is for Linux. On Windows, use install.ps1."
case "$(uname -m)" in
  x86_64 | amd64) target=x86_64-unknown-linux-musl ;;
  *) fail "there is no download for $(uname -m) yet. Build it with: cargo install --locked --git https://github.com/$repository casyopea" ;;
esac

if [ "$version" = latest ]; then
  default_source="https://github.com/$repository/releases/latest/download"
else
  default_source="https://github.com/$repository/releases/download/$version"
fi
source="${CASYOPEA_DOWNLOAD_URL:-$default_source}"
archive="casyopea-$target.tar.gz"

if command -v curl >/dev/null 2>&1; then
  download() { curl --proto '=https,http' -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
  download() { wget -q "$1" -O "$2"; }
else
  fail "curl or wget is needed."
fi
command -v sha256sum >/dev/null 2>&1 || fail "sha256sum is needed."

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

echo "Downloading $archive"
download "$source/$archive" "$work/$archive" || fail "could not download $source/$archive"
download "$source/$archive.sha256" "$work/$archive.sha256" || fail "could not download the checksum"

expected=$(cut -d ' ' -f 1 "$work/$archive.sha256")
found=$(sha256sum "$work/$archive" | cut -d ' ' -f 1)
if [ -z "$expected" ] || [ "$expected" != "$found" ]; then
  fail "the checksum does not match, nothing was installed."
fi

tar -xzf "$work/$archive" -C "$work" casyopea
mkdir -p "$folder"
mv -f "$work/casyopea" "$folder/casyopea"
chmod 755 "$folder/casyopea"
echo "Installed $("$folder/casyopea" --version) in $folder"

case ":$PATH:" in
  *":$folder:"*) echo "Run: casyopea" ;;
  *) echo "Add $folder to your PATH, then run: casyopea" ;;
esac
