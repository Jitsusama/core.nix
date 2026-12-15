#!/usr/bin/env bash
# Keeps, in the file named second, when this machine's system first met
# the commit named first: one line, «COMMIT SECONDS» and a line end, the
# seconds since 1970 of the first run that found another commit there,
# or none. A run that finds this commit's own line whole writes nothing,
# so the moment stays the first one through every later activation.
#
# The line is written to a file beside it and renamed over it, so a
# reader meets the old line or the new one and never half of either; its
# data is synced first, so a power cut leaves no empty file where a line
# stood. The folder is made for anyone to read: the node that reads the
# line runs as an account, not as root.
commit=$1
file=$2
folder=$(dirname "$file")

held=""
when=""
if [ -f "$file" ]; then
  read -r held when < "$file" || true
fi
case "$when" in
  "" | *[!0-9]*) ;;
  *)
    if [ "$held" = "$commit" ] && printf '%s %s\n' "$commit" "$when" | cmp -s - "$file"; then
      exit 0
    fi
    ;;
esac

mkdir -p "$folder"
chmod 0755 "$folder"
fresh=$(mktemp "$folder/.since.XXXXXX")
trap 'rm -f "$fresh"' EXIT
now=$(date +%s)
printf '%s %s\n' "$commit" "$now" > "$fresh"
chmod 0644 "$fresh"
sync "$fresh"
mv -f "$fresh" "$file"
