# shellcheck shell=bash # writeShellApplication gives it bash.
# node-maker STATE FROM: keeps FROM, the maker a made machine's metadata
# names, as its node's own record of who made it in STATE (mycelium's
# state folder), before the node runs (node-starts.sh). The record is read
# at a take (mycelium#1572; EBA482F1 b6eabfcb). Where neither `made-by`
# nor `said-made-by` stands, it writes FROM to `made-by`, beside and
# renamed, making STATE first if this is the first start, so the record
# is the image's, not a link's hello's (EBA482F1 f24a69b8). Where the mark
# `said-made-by` stands, a link's hello kept the record on its first word,
# which a node at core 3dd57766 or later reads as no record (mycelium
# src/share/exchange.rs `maker_said_first`; KP0L6A dff1e2f4): the
# metadata is the hand that knows the maker, so FROM is written to
# `made-by`, beside and renamed, and then the mark is removed, the order
# the node's own words ask (src/link/beside.rs). A `made-by` standing
# alone is the image's, and stays. Each thing done or not done is said on
# one stderr line, and it ends 0 either way, so the node starts.
case ${1-} in
-h | --help)
  cat <<'EOF'
node-maker  keeps a made machine's maker for its node

USAGE
  node-maker STATE FROM

  Run by the node's start before the node. It writes FROM,
  the maker the metadata names, to made-by in STATE where
  none stands or where a link's hello said it first.

EXIT
  0 always, each thing done or not done said on stderr
EOF
  exit 0
  ;;
*) ;;
esac
state=${1:?STATE, the state folder}
from=${2-}
if [[ ! ${from} =~ ^[a-z0-9][a-z0-9-]*$ ]]; then
  printf 'mycelium-node: no maker is named in the metadata, so made-by is not kept\n' >&2
  exit 0
fi
made=${state}/made-by
mark=${state}/said-made-by
marked=no
if [[ -e ${mark} || -L ${mark} ]]; then marked=yes; fi
if [[ ! -e ${made} && ! -L ${made} && ${marked} == no ]]; then
  { [[ -d ${state} ]] || { mkdir -p -- "${state%/*}" && mkdir -m 0700 -- "${state}"; }; } &&
    printf '%s\n' "${from}" >"${state}/.made-by.new" &&
    mv -T -- "${state}/.made-by.new" "${made}" ||
    printf 'mycelium-node: the maker was not kept as made-by\n' >&2
  exit 0
fi
if [[ ${marked} == no ]]; then exit 0; fi
if printf '%s\n' "${from}" >"${state}/.made-by.new" &&
  mv -T -- "${state}/.made-by.new" "${made}" &&
  rm -f -- "${mark}"; then
  printf 'mycelium-node: the maker a link said first is laid as %s, the maker the metadata names\n' "${from}" >&2
else
  printf 'mycelium-node: the maker a link said first was not laid as %s\n' "${from}" >&2
fi
exit 0
