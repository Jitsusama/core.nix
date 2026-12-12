//! What runs on a cell's machine as a picture crosses to it: four
//! short scripts for `sh`, each handed its values as arguments and
//! none written into it, so nothing a session's id or a picture
//! holds is read as a command there.

/// Makes the session's folder under the top one, each his account's
/// alone, and a folder for the pieces, and says the name the picture
/// goes by. `$1` is the top folder and `$2` the session's. What it
/// makes it sets to his alone by name, since a folder made where
/// its parent hands down rights of its own is made with those.
pub(super) const FIRST: &str = r#"set -eu
umask 077
for folder in "$1" "$1/$2"; do
  if [ ! -L "$folder" ] && [ ! -e "$folder" ]; then
    mkdir "$folder"
    chmod 700 "$folder"
  fi
  if [ -L "$folder" ] || [ ! -d "$folder" ] || [ ! -O "$folder" ]; then
    echo "$folder is a link, or isn't this account's" >&2
    exit 77
  fi
  if [ -n "$(find "$folder" -prune \( -perm -020 -o -perm -002 \))" ]; then
    echo "$folder can be written by others" >&2
    exit 77
  fi
done
id=$(cat /proc/sys/kernel/random/uuid 2>/dev/null || uuidgen)
mkdir "$1/$2/.parts-$id"
chmod 700 "$1/$2/.parts-$id"
echo "$id"
"#;

/// Writes one piece, `$5`, as the file `$4` among the pieces of the
/// picture `$3`, and never over one that is there. One piece a run:
/// the far end's fence joins a run's whole command into one string
/// and holds that to 126,976 bytes (seen from his home, 2026-12-12:
/// eight pieces in one run were refused, one is taken).
pub(super) const PIECES: &str = r#"set -eu
umask 077
set -C
printf %s "$5" > "$1/$2/.parts-$3/$4"
"#;

/// Joins the `$4` pieces of the picture `$3` in their order, writes
/// what they spell as its file, never over one that is there, takes
/// the pieces away, and says the file's sum. `$5` is how a file of
/// its kind ends. The pieces are joined in a pipe and never in a
/// file among them: a program of his account there can plant a
/// link at any name in that folder, and an append follows one. A
/// piece that can't be read is told by the sum, not by the loop.
pub(super) const LAST: &str = r#"set -eu
umask 077
set -C
parts=$1/$2/.parts-$3
file=$1/$2/pi-clipboard-$3.$5
at=0
while [ "$at" -lt "$4" ]; do
  cat "$parts/$at"
  at=$((at + 1))
done | base64 -d > "$file"
chmod 600 "$file"
rm -r "$parts"
sha256sum < "$file"
"#;

/// Removes the pieces of the picture `$3` and its file.
pub(super) const REMOVES: &str = r#"rm -rf "$1/$2/.parts-$3" "$1/$2/pi-clipboard-$3.$4"
"#;
