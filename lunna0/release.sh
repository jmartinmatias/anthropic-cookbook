#!/bin/sh
# Says if this can be released: exit 0 if so, 1 if not. Takes about a minute the first time.
# Usage: sh release.sh
unset LUNNA LUNNA_LIBRARY PREFIX
CDPATH= cd -- "$(dirname -- "$0")" || exit 1
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
# So that all temporary files go, also those of a test that fails.
export TMPDIR="$work"
fit=yes

# part NAME COMMAND...: one line for each part, and the end of its output if it failed.
part() {
  name=$1; shift
  if "$@" > "$work/log" 2>&1; then
    echo "ok    $name"
  else
    echo "FAIL  $name"
    tail -n 20 "$work/log" | cut -c 1-300 | sed 's/^/      /'
    fit=no
  fi
}

# demo FILE VERDICTS: it ends well, and gives these verdicts in this order.
demo() {
  sh "examples/$1" > "$work/demo" 2>&1; code=$?
  cat "$work/demo"
  seen=$(grep -o '"verdict":"[^"]*"' "$work/demo" | cut -d '"' -f 4 | tr '\n' ' ')
  echo "exit $code, verdicts: $seen"
  echo "wanted 0, verdicts: $2 "
  [ "$code" = 0 ] && [ "$seen" = "$2 " ]
}

package() {
  sh package.sh || return 1
  version=$(target/release/lunna --version | tr ' ' '-')
  host=$(rustc -vV | sed -n 's/^host: //p')
  (cd dist && sha256sum -c "$version-$host.tar.gz.sha256") &&
    mkdir "$work/new" && tar -xzf "dist/$version-$host.tar.gz" -C "$work/new" || return 1
  mv "$work/new/$version-$host" "$work/unpacked"
  # A library that it still loads may be missing elsewhere.
  ! ldd "$work/unpacked/lunna" | grep '=>'
}

# It leaves alone what has the same name and is not lunna, here a folder.
installed() {
  mkdir -p "$HOME/.local/bin/lunna" && ! sh "$work/unpacked/install.sh" && rmdir "$HOME/.local/bin/lunna" &&
    sh "$work/unpacked/install.sh" &&
    cmp "$work/unpacked/lunna" "$HOME/.local/bin/lunna" &&
    "$HOME/.local/bin/lunna" --version
}

# What the README says under "First use", word for word, with the program that was installed.
first_use() {
  awk '/^## / { on = /First use/ }
    !on { next }
    /^```/ { if (file) print "EOF"
             file = ""; code = !code
             if (code && $0 == "```") { file = name; print "cat > " file " <<\"EOF\"" }
             next }
    code { print; next }
    match($0, /[a-z]+\.lunna0/) { name = substr($0, RSTART, RLENGTH) }' "$work/unpacked/README.md" > "$work/first.sh"
  mkdir "$work/first"
  (cd "$work/first" && PATH=$HOME/.local/bin:$PATH sh -ex "$work/first.sh") > "$work/first.log" 2>&1; code=$?
  cat "$work/first.log"
  [ "$code" = 0 ] && grep -q '"done":true' "$work/first.log" && [ "$(tail -n 1 "$work/first.log")" = "not done" ]
}

# script FILE: ends well, and leaves nothing where it was started from.
script() {
  mkdir "$work/here"
  (cd "$work/here" && sh "$1"); code=$?
  left=$(ls -A "$work/here"); rm -rf "$work/here"
  [ -z "$left" ] || echo "It left behind: $left"
  [ "$code" = 0 ] && [ -z "$left" ]
}

contents() { (cd "$work/unpacked" && find . -type f -exec sha256sum {} + | sort -k 2); }

untouched() {
  contents | diff "$work/contents" - && ! cat "$work/cargo-was-called" 2> /dev/null
}

removed() {
  sh "$work/unpacked/install.sh" --remove || return 1
  find "$HOME" ! -type d | tee "$work/left"
  [ ! -s "$work/left" ]
}

part "tests" cargo test --release --locked --offline
part "examples/demo.sh" demo demo.sh \
  "rejected rejected run-failed rejected rejected attested attested admitted replayed expired expired"
part "examples/approval_demo.sh" demo approval_demo.sh \
  "rejected rejected approved admitted expired rejected"
part "package" package
[ -d "$work/unpacked" ] || { echo "not fit to release, and without a package there is no more to try"; exit 1; }

# From here on as on a machine without Rust, with nothing but the package.
mkdir "$work/bin" "$work/home"
printf '#!/bin/sh\necho "cargo was called: $*" | tee "%s" >&2\nexit 99\n' "$work/cargo-was-called" > "$work/bin/cargo"
chmod +x "$work/bin/cargo"
PATH=$work/bin:$PATH HOME=$work/home
export PATH HOME

part "install" installed
part "first use, as in the README" first_use
contents > "$work/contents"
for dir in "$work"/unpacked/usecases/*/; do
  part "usecases/$(basename "$dir")" script "${dir}run.sh"
done
part "connect" script "$work/unpacked/connect/test.sh"
part "no script changed the package or called cargo" untouched
part "remove" removed

if [ $fit = yes ]; then echo "fit to release"; else echo "not fit to release"; exit 1; fi
