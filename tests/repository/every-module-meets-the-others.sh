# shellcheck shell=bash
# Every module core offers is brought into some example machine, so each
# meets every other before a machine repository's machine does: a module
# no role, hardware, example or other module brings would clash with the
# rest only on a real machine, past every check here.
#
# It takes the repository and a file of "<system>Modules <name>" lines, one
# for each output, and counts a module brought when a role, a hardware
# model, an example or a machine flake.nix builds itself, such as the
# guide's stick, names it as an output, there or in one of the lists of
# modules flake.nix reads from beside it, or a role, a hardware model or
# another module imports its file by path. Checks and tests don't count,
# since they build a module alone rather than beside the others, and nor
# does the module's own folder. It searches from the repository's root,
# since ripgrep reads a glob holding a slash from where it runs. A tree
# without one of the lists, as the made-up one its check plants, is
# searched for the rest, with nothing said of the one it lacks.
#
# A line that ends "apart" names a module handed what differs at every
# commit, as the commit itself: a machine built here that took it would be
# another machine at each, and every check that builds one would read as
# changed by every change. Such a module is held to the opposite, that no
# role, hardware model or example names it; its own checks read it beside
# a bare machine.
set -euo pipefail

outputs=$(realpath "$2")
cd "$1"

unbrought=()
taken=()
while read -r system name apart; do
  # A name ends where a character a name can't hold follows, so guide isn't
  # taken as brought where only guide-stick is.
  named="$system\\.$name([^a-z0-9_-]|\$)"
  if [[ $apart == apart ]]; then
    if rg --quiet --glob '*.nix' "$named" roles hardware examples; then
      taken+=("$system.$name")
    fi
    continue
  fi
  if rg --quiet --glob '*.nix' "$named" roles hardware examples ||
    rg --quiet --no-messages "self\\.$named" \
      flake.nix darwin-modules.nix home-modules.nix nixos-modules.nix; then
    continue
  fi
  if rg --quiet --glob '*.nix' --glob '!checks.nix' --glob '!**/checks/**' \
    --glob '!**/tests/**' --glob "!modules/$name/**" \
    "(modules/|\\.\\./)$name/[a-z-]+\\.nix" roles hardware modules; then
    continue
  fi
  unbrought+=("$system.$name")
done <"$outputs"

if ((${#unbrought[@]} > 0)); then
  echo "No role, hardware, example or other module brings these, so they meet" >&2
  echo "the rest only on a machine; import each in an example (examples/):" >&2
  printf '  %s\n' "${unbrought[@]}" >&2
fi
if ((${#taken[@]} > 0)); then
  echo "A role, a hardware model or an example names these, each kept apart" >&2
  echo "since it would make that machine another at every commit; take it out:" >&2
  printf '  %s\n' "${taken[@]}" >&2
fi
((${#unbrought[@]} + ${#taken[@]} == 0))
