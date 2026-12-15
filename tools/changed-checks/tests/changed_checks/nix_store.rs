//! The stand-in for nix-store that the tests put first on the path,
//! beside the others `main.rs` holds, which is long enough without it.

/// nix-store as changed-checks asks it what takes the flake's source in:
/// what `referrers` lists, once a test writes it, and else nothing; and,
/// once asked of the copy of the source `nix store add` names, what
/// `copy-referrers` lists too. Asked where a source with a NAR hash sits,
/// it says `fixed.<hash>`, once a test writes it. Asked whether it holds
/// paths as valid, it answers as nix-store 2.35.6 was seen to on 6
/// December, and records what it was asked in `validity-asked`, a line
/// an ask:
/// - its store's folder is the stand-in's own, and a path is in it by
///   the folder its file is in, however that is spelled; a path within
///   a folder there is answered of as that folder; a path elsewhere,
///   or not written from the root, is not in the store, which fails
///   the ask whole;
/// - it holds each path that is a file but those `invalid` lists, once a
///   test writes it; told to `--print-invalid`, it names each it doesn't
///   hold as the store spells it and ends well, and otherwise says of
///   the first what Nix says and fails;
/// - a word beginning `-` before a `--` is an option taken, which it
///   records in `flags-taken`, and one after it is an unknown flag;
/// - once a test writes `store-down`, it can't be asked, and says so;
/// - once a test writes `store-slow`, it dwells a moment before it
///   answers, so asks made beside each other are under way together;
/// - once a test writes `names-also`, it names each path that lists
///   too, as it would a path asked of under another spelling.
///
/// Asked what derivations rest on, it records the ask in
/// `requisites-asked` and answers what `beneath` lists, once a test
/// writes it, or that it can't be asked, once one writes `store-down`.
pub const NIX_STORE: &str = r#"#!/bin/sh
if [ "$1" = --print-fixed-path ]; then
  cat "$STAND_IN/fixed.$4" 2>/dev/null || exit 1
  exit 0
fi
if [ "$1" = --check-validity ]; then
  shift
  echo "$@" >> "$STAND_IN/validity-asked"
  [ -e "$STAND_IN/store-slow" ] && sleep 0.3
  if [ -e "$STAND_IN/store-down" ]; then
    echo "error: cannot connect to socket at '/nix/var/nix/daemon-socket/socket': \
No such file or directory" >&2
    exit 1
  fi
  listed=
  while [ $# -gt 0 ] && [ "$1" != -- ]; do
    case "$1" in
      --print-invalid) listed=yes ;;
      -*) echo "$1" >> "$STAND_IN/flags-taken" ;;
      *) break ;;
    esac
    shift
  done
  [ "$1" = -- ] && shift
  for path in "$@"; do
    case "$path" in
      -*) echo "error: unknown flag '$path'" >&2; exit 1 ;;
      /*) ;;
      *) echo "error: path \"$path\" is not in the Nix store" >&2; exit 1 ;;
    esac
    in=$(cd "$(dirname "$path")" 2>/dev/null && pwd)
    case "$in" in
      "$STAND_IN") path="$in/$(basename "$path")" ;;
      "$STAND_IN"/*) within=${in#"$STAND_IN"/}; path="$STAND_IN/${within%%/*}" ;;
      *) echo "error: path '$path' is not in the Nix store" >&2; exit 1 ;;
    esac
    if grep -qxF "$path" "$STAND_IN/invalid" 2>/dev/null || [ ! -e "$path" ]; then
      [ -n "$listed" ] || { echo "error: path '$path' is not valid" >&2; exit 1; }
      echo "$path"
    fi
  done
  [ -n "$listed" ] && cat "$STAND_IN/names-also" 2>/dev/null
  exit 0
fi
if [ "$1 $2" = "--query --requisites" ]; then
  shift 2
  echo "$@" >> "$STAND_IN/requisites-asked"
  if [ -e "$STAND_IN/store-down" ]; then
    echo "error: cannot connect to socket at '/nix/var/nix/daemon-socket/socket'" >&2
    exit 1
  fi
  cat "$STAND_IN/beneath" 2>/dev/null
  exit 0
fi
[ "$1 $2" = "--query --referrers-closure" ] || exit 1
shift 2
cat "$STAND_IN/referrers" 2>/dev/null
for path in "$@"; do
  [ "$path" = "$STAND_IN/copy" ] && cat "$STAND_IN/copy-referrers" 2>/dev/null
done
exit 0
"#;
