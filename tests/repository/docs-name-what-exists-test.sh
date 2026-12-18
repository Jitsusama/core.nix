# shellcheck shell=bash
# Shows docs-name-what-exists.sh reads a backticked path from the top of
# each crate or Node package its doc lies in, and from none for a doc that
# lies in none, over a made-up tree: a crate under a folder, a member crate
# below it, a package beside them, and top folders named as their own are.
# A link to an address or a mailbox is passed by, and a link to a file is
# still looked for, cut at a colon as a line's number is written. A path that lies only in
# the crate passes from a doc below the crate's top and from its
# member's, and is refused, by name, from a doc outside the crate; one
# that lies nowhere is refused from the crate's docs; a place on a page
# is left off the path looked for and kept in what is named and
# exempted; and an exemption whose mention now names something there is
# refused as stale. A folder of check descriptions is read only where it is
# named, each .nix file in it for its backticked paths from the root and
# for no link, and a path there that lies nowhere is refused by its file.
# Usage: docs-name-what-exists-test.sh CHECK
set -euo pipefail

check=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tree=$work/tree
mkdir -p "$tree/docs" "$tree/tests" "$tree/plain" \
  "$tree/held/crate/docs" "$tree/held/crate/tests" "$tree/held/crate/member/src"
: >"$tree/held/crate/Cargo.toml"
: >"$tree/held/crate/member/Cargo.toml"
: >"$tree/held/crate/tests/case.rs"
: >"$tree/held/crate/docs/page.md"
: >"$work/none"
cat >"$tree/held/crate/README.md" <<'DOC'
The case is `tests/case.rs`, said on `docs/page.md#part`.
DOC
cat >"$tree/held/crate/docs/guide.md" <<'DOC'
A doc below the crate's top says `tests/case.rs` from that top.
DOC
cat >"$tree/held/crate/member/src/README.md" <<'DOC'
A member says the workspace's `tests/case.rs` from the workspace's top.
DOC
mkdir -p "$tree/held/package/docs" "$tree/held/package/tests"
: >"$tree/held/package/package.json"
: >"$tree/held/package/tests/unit.ts"
cat >"$tree/held/package/docs/guide.md" <<'DOC'
A doc below a package's top says `tests/unit.ts` from that top, links
[a site](https://example.org/a/page), [a mailbox](mailto:someone@example.org)
and [a line of its neighbour](../package.json:1), and [a place](#here) of its own.
DOC
if ! bash "$check" "$tree" "$work/none"; then
  echo "It refused a path that lies at the top of a crate or a package its doc lies in," \
    "or a link to an address, a mailbox or a file that is there." >&2
  exit 1
fi

cat >"$tree/held/crate/GONE.md" <<'DOC'
Nothing is at `tests/gone.rs`, nor at `docs/gone.md#part`.
DOC
cat >>"$tree/held/crate/docs/guide.md" <<'DOC'
Nothing at the crate's top is `tests/gone.rs`.
DOC
cat >>"$tree/held/package/docs/guide.md" <<'DOC'
Nothing at the package's top is `tests/gone.ts`, and [no page](gone.md:3) is beside this.
DOC
cat >"$tree/plain/README.md" <<'DOC'
No crate holds this doc, so `tests/case.rs` is read from the root.
DOC
if bash "$check" "$tree" "$work/none" 2>"$work/said"; then
  echo "It passed a path that lies nowhere its doc is read from." >&2
  exit 1
fi
cat >"$work/refused" <<'SAID'
  held/crate/GONE.md: `tests/gone.rs`
  held/crate/GONE.md: `docs/gone.md#part`
  held/crate/docs/guide.md: `tests/gone.rs`
  held/package/docs/guide.md: (gone.md)
  held/package/docs/guide.md: `tests/gone.ts`
  plain/README.md: `tests/case.rs`
SAID
sed 1d "$work/said" >"$work/named"
if ! diff "$work/named" "$work/refused"; then
  echo "It refused other than the six paths that lie nowhere, as the lines above show." >&2
  exit 1
fi

printf '%s\n' 'held/crate/GONE.md tests/gone.rs' 'held/crate/GONE.md docs/gone.md#part' \
  'held/crate/docs/guide.md tests/gone.rs' 'held/package/docs/guide.md gone.md' \
  'held/package/docs/guide.md tests/gone.ts' 'plain/README.md tests/case.rs' >"$work/exempt"
if ! bash "$check" "$tree" "$work/exempt"; then
  echo "It refused a mention exempted as its doc writes it." >&2
  exit 1
fi

echo 'held/crate/README.md docs/page.md#part' >>"$work/exempt"
if bash "$check" "$tree" "$work/exempt" 2>"$work/said"; then
  echo "It passed an exemption whose mention names something there." >&2
  exit 1
fi
if ! grep -qxF '  held/crate/README.md docs/page.md#part' "$work/said"; then
  echo "It didn't name the stale exemption it refused:" >&2
  cat "$work/said" >&2
  exit 1
fi

sed -i '$d' "$work/exempt"
mkdir -p "$tree/described/deeper"
: >"$tree/docs/there.md"
cat >"$tree/described/a-check.nix" <<'DESCRIPTION'
''
  the page `docs/there.md` is read,
  and [no link](gone.md) is
''
DESCRIPTION
cat >"$tree/described/deeper/unread.nix" <<'DESCRIPTION'
''
  nothing is at `docs/gone.md`
''
DESCRIPTION
cat >"$tree/described/stray.txt" <<'DESCRIPTION'
nothing is at `docs/gone.md`
DESCRIPTION
if ! bash "$check" "$tree" "$work/exempt" described; then
  echo "It refused a description naming a path that is there, read a link in one," \
    "or read a file that is no description of the folder named." >&2
  exit 1
fi
cat >"$tree/described/another-check.nix" <<'DESCRIPTION'
''
  nothing is at `docs/gone.md`,
  nor at `tests/gone.rs`
''
DESCRIPTION
if ! bash "$check" "$tree" "$work/exempt"; then
  echo "It read a folder of descriptions it wasn't told of." >&2
  exit 1
fi
if bash "$check" "$tree" "$work/exempt" described 2>"$work/said"; then
  echo "It passed a description naming a path that lies nowhere." >&2
  exit 1
fi
cat >"$work/refused" <<'SAID'
  described/another-check.nix: `docs/gone.md`
  described/another-check.nix: `tests/gone.rs`
SAID
sed 1d "$work/said" >"$work/named"
if ! diff "$work/named" "$work/refused"; then
  echo "It refused other than the two paths a description names that lie nowhere," \
    "as the lines above show." >&2
  exit 1
fi
if bash "$check" "$tree" "$work/exempt" described/gone 2>/dev/null; then
  echo "It passed a folder of descriptions that isn't there." >&2
  exit 1
fi
if bash "$check" "$tree" "$work/exempt" "$tree/described" 2>/dev/null; then
  echo "It passed a folder of descriptions named from the machine's top, which it reads none of." >&2
  exit 1
fi
