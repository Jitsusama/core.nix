# shellcheck shell=bash
# Runs pi-ask (modules/pi/ask.nix) as two machines set it up, over stand-ins
# for pi and pi-claude that write down how they were started. On pi's own
# plan, pi is started speaking RPC with nothing loaded but the extensions the
# machine names, the digest of what's true on it and the launcher's tool, its
# one tool, on the model it names; on the Claude plan, pi-claude is started
# the same way instead, and pi is not. On a device whose extensions
# are managed centrally, where pi refuses --no-extensions, pi-ask leaves the
# flag out and loads the machine's extensions all the same. Started with no
# more than a user service has, as the launcher starts it, pi-ask puts the
# machine's folders ahead on pi's PATH, in the order named, and the pi it
# starts is the one it was started beside, or the one the machine names by
# its path, never one in those folders and never by its bare name; with
# neither it says so and starts nothing. Stopped as the
# shell's service stops, every process at once, pi is gone at once, however
# long it would take to wind down, and it reads what the launcher asks.
# Started with --no-launcher, as Explain It starts it, it has no tools at
# all, the launcher's either, on either plan, and its prompt names none.
# usage: pi-ask-answers-on-the-machines-plan.sh <pi-ask on pi's plan>
#          <pi-ask on the Claude plan> <the stand-in pi-claude>
#          <the machine's first folder, holding a pi> <pi-ask with a pi named>
#          <the pi-ask of an account whose machine names /a/machines/pi>
set -euo pipefail

on_pi=$1
on_claude=$2
folder=$4
on_named=$5
of_account=$6
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin"
said=$work/said

fail() {
  echo "$1"
  cat "$said" 2> /dev/null || true
  exit 1
}

# A stand-in pi that writes down how it was started, unless it was only
# asked its version; a managed one refuses --no-extensions, as a device's
# centrally managed pi does.
printf '#!%s\n' "$BASH" > "$work/bin/pi"
cat >> "$work/bin/pi" << 'EOF'
for argument in "$@"; do
  if [ -n "${MANAGED:-}" ] && [ "$argument" = --no-extensions ]; then
    echo "pi: this device has managed Pi extensions." >&2
    exit 1
  fi
done
for argument in "$@"; do
  if [ "$argument" = --version ]; then
    echo 1.4.0
    exit 0
  fi
done
{
  echo "started pi"
  echo "path $PATH"
  printf 'arg %s\n' "$@"
} > "$SAID"
# A pi that winds down slowly once told to stop, as a real one does, saying
# what it was asked first.
if [ -n "${SLOW_TO_STOP:-}" ]; then
  trap 'echo "pi winding down" >> "$SAID"' TERM
  IFS= read -r asked
  echo "heard $asked" >> "$SAID"
  echo "pid $$" >> "$SAID"
  while :; do sleep 0.1; done
fi
EOF
chmod +x "$work/bin/pi"
export PATH=$work/bin:$PATH SAID=$said

has() { grep -qxF -- "$1" "$said" || fail "it wasn't given $1"; }
# The pi in the machine's first folder writes to a file of its own each
# time it starts, for its version too, which nothing here wipes.
only_ours() { [ ! -e "$said.folder" ] || fail "the pi in a folder put ahead was started"; }
lacks() { ! grep -qxF -- "$1" "$said" || fail "it was given $1"; }
follows() {
  grep -A1 -xF -- "arg $1" "$said" | grep -qxF -- "arg $2" ||
    fail "$1 wasn't followed by $2"
}
digests() {
  grep -A1 -xF -- "arg -e" "$said" | grep -q -- '-ask-digest.ts$' ||
    fail "the digest wasn't loaded"
}
# Where there's a launcher, its tool is the one tool, and no MCP server's.
launches() {
  grep -A1 -xF -- "arg -e" "$said" | grep -q -- '-ask-launcher.ts$' ||
    fail "the launcher's tool wasn't loaded"
  follows --tools launcher
  follows --exclude-tools 'mcp__*'
  lacks "arg --no-tools"
  grep -q -- '^arg .*use it first' "$said" || fail "its prompt doesn't say to use its tool"
}
# How many extensions it was started with.
loaded() { grep -cxF -- "arg -e" "$said" || true; }

"$on_pi" --verbose
has "started pi"
for argument in --mode --no-session --no-extensions --no-skills \
  --no-context-files --no-prompt-templates --verbose; do
  has "arg $argument"
done
follows --mode rpc
follows --thinking off
follows --model anthropic/claude-haiku-4-5
grep -A1 -xF -- "arg -e" "$said" | grep -qxF "arg /extensions/a-proxy" ||
  fail "the machine's first extension wasn't loaded"
grep -A1 -xF -- "arg -e" "$said" | grep -qxF "arg /extensions/another" ||
  fail "the machine's second extension wasn't loaded"
extensions=$(loaded)
[ "$extensions" = 4 ] ||
  fail "it loaded more than the machine named, the digest and the launcher's tool"
digests
launches

# With no launcher, no tools: not its tool, nor any MCP server's.
untooled() {
  has "arg --no-tools"
  lacks "arg --tools"
  lacks "arg --no-launcher"
  ! grep -A1 -xF -- "arg -e" "$said" | grep -q -- '-ask-launcher.ts$' ||
    fail "the launcher's tool was loaded"
  ! grep -q -- '^arg .*use it first' "$said" || fail "its prompt names a tool"
}
: > "$said"
"$on_pi" --no-launcher
has "started pi"
follows --mode rpc
untooled
extensions=$(loaded)
[ "$extensions" = 3 ] || fail "with no launcher, it loaded more than the machine named and the digest"
: > "$said"
"$on_claude" --no-launcher
has "started pi-claude"
untooled
extensions=$(loaded)
[ "$extensions" = 1 ] || fail "with no launcher, it loaded more than the digest"

# The folders go ahead for what pi's extensions run. The first holds a pi
# of its own, and the one pi-ask was started beside is still the one that
# starts, the folder's never.
: > "$said"
env -i PATH="$work/bin" SAID="$said" "$on_pi"
has "started pi"
has "path $folder:/folders/another:$work/bin"
only_ours

# A pi the machine names by its path starts, whatever the PATH holds, and
# with no pi on it at all.
: > "$said"
"$on_named"
has "started the named pi"
lacks "started pi"
only_ours
follows --mode rpc
mkdir "$work/none"
: > "$said"
env -i PATH="$work/none" SAID="$said" "$on_named"
has "started the named pi"

# An account's pi-ask starts the pi its machine names: there's none at
# that path here, so it fails naming it, the pi beside it left unstarted.
: > "$said"
if "$of_account" 2> "$work/missing"; then
  fail "an account's pi-ask started without the pi its machine names"
fi
grep -q '/a/machines/pi' "$work/missing" ||
  fail "an account's pi-ask didn't start the pi its machine names"
lacks "started pi"

# With no pi named and none beside it, it says so and starts nothing.
: > "$said"
refused=0
env -i PATH="$work/none" SAID="$said" "$on_pi" 2> "$work/refused" || refused=$?
[ "$refused" = 78 ] ||
  fail "with no pi to start it exited $refused, not 78 as a setting left wrong does"
grep -q 'no pi is named (jitsusama.pi.program)' "$work/refused" ||
  fail "it didn't say it had no pi, or which setting names one"
only_ours

# Nothing in it starts pi by its bare name, which the PATH it makes
# answers: no line of it, its comments and its help apart, has pi where a
# command goes. The runs above and below hold the starts it makes today;
# this holds one written in later that they don't reach.
words='if|then|else|elif|do|while|until|asks|exec|command|env|nohup|timeout [0-9.]+'
starts="(^|[;&|(!]|\\<(${words}))"
if sed -e "/<< 'EOF'/,/^EOF$/d" -e '/^[[:space:]]*#/d' "$on_pi" |
  grep -nE "${starts}[[:space:]]*\"?pi\"?([[:space:];)&|]|$)"; then
  fail "pi-ask starts pi by its bare name"
fi

# Stopped as systemd stops the shell's service, each of its processes told
# at once, pi is gone within a second rather than waited on.
: > "$said"
echo '{"type":"prompt"}' > "$work/asked"
SLOW_TO_STOP=1 "$on_pi" < "$work/asked" &
asking=$!
for _ in $(seq 200); do
  grep -q '^pid ' "$said" && break
  sleep 0.05
done
has 'heard {"type":"prompt"}'
slow=$(sed -n 's/^pid //p' "$said")
kill -TERM "$asking" "$slow"
for _ in $(seq 20); do
  kill -0 "$slow" 2> /dev/null || break
  sleep 0.05
done
if kill -0 "$slow" 2> /dev/null; then
  kill -KILL "$slow"
  fail "pi was still winding down a second after the stop"
fi
wait "$asking" || true

: > "$said"
MANAGED=1 "$on_pi"
has "started pi"
lacks "arg --no-extensions"
follows --mode rpc
follows --model anthropic/claude-haiku-4-5
extensions=$(loaded)
[ "$extensions" = 4 ] ||
  fail "on a managed device, the machine's extensions weren't loaded"
digests
launches

: > "$said"
"$on_claude"
has "started pi-claude"
lacks "started pi"
follows --mode rpc
follows --model claude-code/claude-haiku-4-5-20251001
has "arg --no-extensions"
extensions=$(loaded)
[ "$extensions" = 2 ] || fail "it loaded more than the digest and the launcher's tool"
digests
launches

# On pi's own plan, through every run above, the folder's pi never started.
only_ours
