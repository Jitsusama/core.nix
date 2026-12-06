# shellcheck shell=bash
# Whether the launcher's row for the portal keeps a failure in sight: a
# portal that ended well ends its window at once and says nothing more, and
# one that failed is held until Return, then ends with the portal's own
# code, as it does where the terminal is closed under it instead. The
# portal is a stand-in that says the words it was given and ends as told.
# usage: portal-opens.sh OPENS
set -euo pipefail

opens=$1
here=$PWD

{
  printf '#!%s\n' "$BASH"
  cat << 'EOF'
echo "given: $*"
exit "$ENDS"
EOF
} > portal
chmod +x portal

failures=0
# Runs it over a portal that ends with $1, with $2 typed at it, and says
# whether it ended with that code having said $3 after the portal's words.
expect() {
  local code=$1 typed=$2 meant=$3 ended=0
  said=$(printf '%s' "$typed" | ENDS=$code "$BASH" "$opens" "$here/portal" a cell) || ended=$?
  if [ "$ended" != "$code" ] || [ "$said" != "given: a cell$meant" ]; then
    echo "a portal ending with $code: ended with $ended, saying '$said'"
    failures=$((failures + 1))
  fi
}

held=$'\n\nReturn closes this window. '
expect 0 "never read" ""
expect 66 $'\n' "$held"
expect 1 "" "$held"

if [ "$failures" -gt 0 ]; then
  exit 1
fi
