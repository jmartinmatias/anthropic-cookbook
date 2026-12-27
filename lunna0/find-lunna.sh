# The demos, use cases and connect/test.sh read this. They have set `root` to this folder.
# LUNNA becomes the program: what it says already, or the one of the package, of the source or in PATH.
[ -n "${LUNNA:-}" ] || for p in "$root/lunna" "$root/target/release/lunna" "$(command -v lunna)"; do
  if [ -x "$p" ]; then LUNNA=$p; break; fi
done
[ -x "${LUNNA:-}" ] || { echo "There is no lunna yet. Run: sh install.sh" >&2; exit 2; }
export LUNNA
