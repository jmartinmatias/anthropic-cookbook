#!/bin/sh
# An agent tries to approve its own release. Needs ssh-keygen (OpenSSH).
# Usage: sh examples/approval_demo.sh
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
. "$root/find-lunna.sh"
lunna=$LUNNA
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT; cd "$work" || exit 1
say() { printf '\n== %s\n' "$1"; }
# In real life the boss's key lives on another device, out of the agent's reach.
for who in boss agent; do ssh-keygen -q -t ed25519 -N '' -C $who -f $who; done
echo 'version 1' > app

cat > policy.lunna0 <<P
axiom MayShip : Prop
approval boss_ok : MayShip by "$(cat boss.pub)" about "app"
goal ship : MayShip
P
echo 'theorem ship : MayShip := boss_ok' > proof.lunna0
"$lunna" check policy.lunna0 > /dev/null; "$lunna" seal > /dev/null

say "1. The agent writes: Approved. Signed, the boss."
"$lunna" request boss_ok > /dev/null
echo "Approved. Signed, the boss." > boss_ok.request.sig
"$lunna" approve boss_ok

say "2. The agent signs with its own key"
rm boss_ok.request.sig; ssh-keygen -q -Y sign -n lunna0 -f agent boss_ok.request
"$lunna" approve boss_ok

say "3. The boss reads this and signs it"
cat boss_ok.request
rm boss_ok.request.sig; ssh-keygen -q -Y sign -n lunna0 -f boss boss_ok.request
"$lunna" approve boss_ok
"$lunna" check proof.lunna0

say "4. The app changes, and the approval no longer fits"
echo 'version 2' > app
last=$("$lunna" check proof.lunna0); printf '%s\n' "$last"
case $last in *'"verdict":"expired"'*) ;; *) exit 1 ;; esac
