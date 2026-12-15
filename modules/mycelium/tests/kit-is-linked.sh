#!/usr/bin/env bash
# Sees that the link a Linux node is given its kit by leads to it: in
# the packages at $1, gathered as the system gathers an account's, the
# realm $2 has a link at share/mycelium/kits that resolves to a kit of
# that realm in the store at $3, whose bin holds mycelium.
set -euo pipefail

gathered=$1
realm=$2
store=$3

link=$gathered/share/mycelium/kits/$realm
[[ -e $link ]] || {
  echo "the system's gathering of the account's packages holds no kit at $link"
  exit 1
}
folder=$(readlink -f "$link")
[[ $folder == "$store"/*"-mycelium-kit-$realm" ]] || {
  echo "the link at $link leads to $folder, which is no kit of the $realm realm in the store"
  exit 1
}
[[ -x $folder/bin/mycelium ]] || {
  echo "the kit at $folder, which $link leads to, holds no mycelium in its bin"
  exit 1
}
