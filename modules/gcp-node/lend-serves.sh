# shellcheck shell=bash # writeShellApplication gives it bash.
# lend serve on a machine gcp-provider made (nixos.nix), run by the
# mycelium account's user manager: of the realm root kept of the VM's
# metadata at boot (node-said.sh), refusing one the node would refuse
# too, listening on ${listen} and asking the lender's ${budget}, the
# budget the machine that made this one lends by, both its unit's to
# name. Until the realm is kept, this ends, to be started again.
set -euo pipefail
# The realm's shape is held letter by letter, in C's order, whatever
# locale the unit is given (node-said.sh).
LC_ALL=C
# Asked what it does, it says so and starts nothing.
case ${1-} in
-h | --help)
  cat <<'EOF'
mycelium-lend  carries a made machine's model calls

USAGE
  mycelium-lend

  Run by the mycelium account's manager. It reads the realm
  from the folder its unit names and serves the node's lend
  on the socket and by the budget its unit names.

EXIT
  1 nothing is kept yet, or no realm is named;
  else as lend serve ends
EOF
  exit 0
  ;;
*) ;;
esac

[[ -r "${said:?}/realm" ]] || {
  printf 'mycelium-lend: what the metadata says is not kept yet (node-said.service)\n' >&2
  exit 1
}
realm=$(<"${said}/realm")
[[ ${realm} =~ ^[a-z0-9][a-z0-9-]*$ ]] || {
  printf 'mycelium-lend: no realm is named in the metadata\n' >&2
  exit 1
}
exec "${mycelium:?}" --realm "${realm}" lend serve \
  --listen "${listen:?}" --budget "${budget:?}"
