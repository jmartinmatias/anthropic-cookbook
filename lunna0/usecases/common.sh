# For the run.sh of each use case, which reads it first. It finds lunna, goes to a temporary
# copy of the use case, and gives `say` and `want`.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../.." && pwd)
. "$root/find-lunna.sh"

need() { command -v "$1" > /dev/null || { echo "This needs $1, and it is not installed." >&2; exit 2; }; }
need python3

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM
cp -R "$here/." "$work"
chmod -R u+w "$work"
cd "$work"

lunna() { "$LUNNA" "$@"; }
say() { printf '\n== %s\n' "$1"; }

# want EXIT TEXT command...: the command has to end with this exit code and say this text.
want() {
  code=$1 text=$2; shift 2
  out=$("$@" 2>&1) && got=0 || got=$?
  case $out in *"$text"*) said=yes ;; *) said=no ;; esac
  if [ "$got $said" = "$code yes" ]; then
    printf 'ok   %s: exit %s, %s\n' "$*" "$code" "$text"
  else
    printf 'FAIL %s: wanted exit %s and "%s", got exit %s and:\n%s\n' "$*" "$code" "$text" "$got" "$out"
    exit 1
  fi
}

# From the last answer: the hash under this name, `anchor` or `head`.
hash_of() { printf '%s\n' "$out" | sed -n "s/.*\"$1\":\"\([0-9a-f]*\)\".*/\1/p"; }
