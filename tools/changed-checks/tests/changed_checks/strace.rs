//! The stand-in for strace that the tests put first on the path, beside
//! the others `main.rs` holds, which is long enough without it.

/// strace as changed-checks asks it: the trace it writes is `trace`, each
/// SOURCE in it the flake's source, and it runs what it traces, leaving
/// `traced` to say it began. A check evaluated alone, NAME, is traced as
/// `trace.NAME` says, once a test writes it, and waits first until a test
/// has opened and closed `holds.NAME`, a pipe, once it makes one. It
/// refuses to trace with `NIX_CACHE_HOME` set, which Nix reads before
/// `XDG_CACHE_HOME`, so a trace would miss the fresh cache it's given.
pub const STRACE: &str = r#"#!/bin/sh
if [ -n "${NIX_CACHE_HOME+set}" ]; then echo "traced with NIX_CACHE_HOME set" >&2; exit 1; fi
touch "$STAND_IN/traced"
trace="$STAND_IN/trace"
for word in "$@"; do
  case "$word" in
    *'checks: builtins.mapAttrs'*)
      name=$(printf '%s' "$word" | sed -n 's/.*\["\([^" ]*\)"\].*/\1/p')
      [ -n "$name" ] && [ -e "$STAND_IN/trace.$name" ] && trace="$STAND_IN/trace.$name"
      [ -n "$name" ] && [ -p "$STAND_IN/holds.$name" ] && read -r _ < "$STAND_IN/holds.$name" ;;
  esac
done
while [ "$1" != -o ]; do shift; done
sed "s|SOURCE|$STAND_IN/source|g" "$trace" > "$2" 2>/dev/null || : > "$2"
shift 2
exec "$@"
"#;
