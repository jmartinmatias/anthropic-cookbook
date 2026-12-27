#!/bin/sh
# sh install.sh            puts the program at ~/.local/bin/lunna
# sh install.sh --remove   takes this one file away again
# With PREFIX=/usr/local before `sh`, both are about /usr/local/bin/lunna.
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
bin=${PREFIX:-${HOME:?}/.local}/bin

# Does it answer as this program does?
works() { case $("$1" --version 2> /dev/null) in "lunna "[0-9]*) ;; *) false ;; esac; }

# Another program of this name is neither written over nor taken away.
old=
if [ -e "$bin/lunna" ] || [ -L "$bin/lunna" ]; then
  works "$bin/lunna" || {
    echo "What stands at $bin/lunna is not this lunna. Move it away first, or choose another PREFIX." >&2
    exit 1
  }
  old=$("$bin/lunna" --version)
fi

if [ "$*" = --remove ]; then
  [ -n "$old" ] || { echo "There is no $bin/lunna. If it was installed with PREFIX, give the same one here." >&2; exit 1; }
  rm "$bin/lunna" || exit 1
  echo "Removed $bin/lunna. Your ledgers are still where they were."
  exit
elif [ $# -gt 0 ]; then
  sed -n '2,4s/^# //p' "$0" >&2
  exit 2
fi

new=$here/lunna
if [ ! -f "$new" ]; then
  command -v cargo > /dev/null || {
    echo "To build lunna you need Rust 1.89 or newer. A package has it built already." >&2
    exit 1
  }
  (cd "$here" && cargo build --release --locked --offline --target-dir "$here/target") || exit 1
  new=$here/target/release/lunna
fi
works "$new" || { echo "$new doesn't run on this machine." >&2; exit 1; }

# A program that runs can't be written over, but another file can take its name.
mkdir -p "$bin" && cp "$new" "$bin/.lunna.$$" && chmod 755 "$bin/.lunna.$$" && mv -f "$bin/.lunna.$$" "$bin/lunna" || {
  rm -f "$bin/.lunna.$$"
  echo "Could not write $bin/lunna." >&2
  exit 1
}
echo "Installed $bin/lunna${old:+, in place of $old}"
case :$PATH: in
  *":$bin:"*) ;;
  *) printf 'This folder is not in your PATH. This line adds it:\n  export PATH="%s:$PATH"\n' "$bin" ;;
esac
