#!/bin/sh
# Makes dist/lunna-VERSION-HOST.tar.gz, which installs without Rust, and its .sha256 file.
# Usage: sh package.sh
CDPATH= cd -- "$(dirname -- "$0")" || exit 1
host=$(rustc -vV | sed -n 's/^host: //p')
# With the C library built in, it also runs where that one is older or another.
RUSTFLAGS="-C target-feature=+crt-static" \
  cargo build --release --locked --offline --target "$host" --target-dir target/package || exit 1
lunna=target/package/$host/release/lunna
name=$("$lunna" --version | tr ' ' '-')-$host

work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
mkdir -p dist "$work/$name" &&
  cp -R "$lunna" install.sh find-lunna.sh README.md learn examples connect usecases "$work/$name" &&
  # Without the name of whoever packs it.
  tar -C "$work" --owner=0 --group=0 --numeric-owner -czf "dist/$name.tar.gz" "$name" &&
  cd dist && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256" &&
  echo "Made dist/$name.tar.gz"
