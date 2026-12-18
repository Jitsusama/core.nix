# shellcheck shell=bash
# One line of which main's built outputs stand where other machines fetch
# them, and how long after its merge, read from the rows follow-main
# writes on the machines that hand on.
#
# Each follower says what it handed on in a file of its own machine, and
# no one of them knows a main is put: one that had nothing new of a main
# says its paths stand while another still waits for a build of it to be
# put. Read together they say it, to whoever reports on the machines.
#
#   bash tools/share-built/newest-put.sh FOLDER
#   bash tools/share-built/newest-put.sh --sweep FOLDER
#
# It asks no machine. FOLDER is where the carries of the rows land, each
# in a folder of its own: FOLDER/CARRY/ANY/puts-MACHINE.tsv, where a
# later carry of one machine's file lies in a folder whose name sorts
# after an earlier one's, byte by byte, and holds no tab. A carry holds
# every row its machine keeps, its newest 400, so of each machine's file
# the newest carry alone is read.
#
# follow-main.sh, beside this, says what a row holds. A row with no
# second is written again with one when what it handed on stands, so of
# each main, machine and kind the last row alone speaks. A main is put
# where every such last row says a second, none still waiting, cut short
# or failed, and its second is the latest of them: no machine's word that
# it had nothing new puts a main another machine still waits for. The
# line says the newest main put by its merge, when it merged, when its
# outputs stood and how long after the merge, and how old that is; then,
# of the mains merged in the last hour that any row names, how many are
# put, how many of those inside twenty minutes, and the middle lag.
#
# A machine whose nix signs nothing it builds hands on nothing another
# takes, and its follower's row of a call made as its key went begins
# «does not sign». Such a last row is no second owed: the main is put
# where every other last row says its second, and by nobody where no
# other machine has a row of it. The line then names each such machine
# and how many of the hour's mains it was counted out of.
#
# A row «wide» is no main's hand-on and is counted with none. One with no
# second names a main whose merge moved a file that makes every machine
# build a kernel or Qt; one with a second says when kernels or Qt modules
# a machine had built itself stood. Of the last six hours the line ends
# «wide rebuild put» with the newest such second and what stood, or,
# where the newest such main merged after it, that its rebuild is not put
# yet. What stood is whichever kernel or Qt a machine handed on last, of
# that merge or an older head's: no row ties one to a main, so the names
# in the line are what says which.
#
# With --sweep it removes the carries a newer one of the same machine's
# file has replaced, where the carry's folder holds that one file and
# nothing else and the file is over two minutes old, and says how many
# went. An older carry goes only where the newest of its machine's file
# is at least its size, so a carry cut short never replaces a fuller one:
# where it is smaller both stay, and the line says how many stayed for
# that. A follower past its 400th row carries a window that can shrink
# by a row's length, and such a carry stays until a later newest is its
# size. Without --sweep nothing is written or removed.
#
# The times are worked out by gawk, which is the awk of every machine
# this runs on. Its help and failures take the shape every command of
# ours does (docs/commands.md), by hand.
set -euo pipefail

usage() {
  printf '%s\n' "✕ newest-put $1" \
    "  try  bash tools/share-built/newest-put.sh --help" >&2
  exit 64
}

sweep=''
case ${1:-} in
-h | --help)
  cat << 'EOF'
newest-put  which main's built outputs stand where others fetch them

EXAMPLES
  bash tools/share-built/newest-put.sh FOLDER           the line
  bash tools/share-built/newest-put.sh --sweep FOLDER   and replaced carries go

EXIT
  0 one line said · 64 asked wrongly
EOF
  exit 0
  ;;
--sweep)
  sweep=yes
  shift
  ;;
*) ;;
esac
[ "$#" = 1 ] || usage "takes one folder, where the carries of the rows land"
folder=${1%/}
[ -d "$folder" ] || usage "takes a folder that stands, not $1"
# The second it is read as of, which a test names.
now=${NEWEST_PUT_NOW:-}
if [ -z "$now" ]; then now=$(date +%s); fi
[[ $now =~ ^[0-9]{1,12}$ ]] || usage "takes a count of seconds as NEWEST_PUT_NOW, not $now"

# Each machine's file as its newest carry holds it, and the older carries
# of it, each with the newest it was replaced by: sorted by the file's
# name and then, last first, by its carry's folder's.
newest=()
older=()
replaced_by=()
last=''
top=''
found=$(find "$folder" -mindepth 3 -maxdepth 3 -type f -name 'puts-*.tsv' |
  awk -F / '{ print $NF "\t" $(NF - 2) "\t" $0 }' | LC_ALL=C sort -t $'\t' -k 1,1 -k 2,2r |
  cut -f 3)
while IFS= read -r file; do
  # A name that holds a tab or a line's end comes out cut, as a path
  # that is no file under the folder: read, or swept, it would be
  # another's.
  if [[ $file != "$folder"/* ]] || [ ! -f "$file" ]; then continue; fi
  if [ "${file##*/}" = "$last" ]; then
    older+=("$file")
    replaced_by+=("$top")
  else
    newest+=("$file")
    last=${file##*/}
    top=$file
  fi
done <<< "$found"

swept=''
if [ -n "$sweep" ]; then
  went=0
  stayed=0
  for at in "${!older[@]}"; do
    file=${older[at]}
    carry=${file%/*/*}
    holds=$(find "$carry" -mindepth 1 | wc -l)
    written=$(stat -c %Y "$file" 2> /dev/null || echo "$now")
    if [ "$holds" != 2 ] || [ $((now - written)) -le 120 ]; then continue; fi
    size=$(stat -c %s "$file" 2> /dev/null || echo 1)
    over=$(stat -c %s "${replaced_by[at]}" 2> /dev/null || echo 0)
    if [ "$over" -ge "$size" ]; then
      rm -rf "$carry"
      went=$((went + 1))
    else
      stayed=$((stayed + 1))
    fi
  done
  swept="; swept $went replaced carries, $stayed stayed (the newest of their machine is smaller)"
fi

# A row is read only where it is whole: a main, its merge second and the
# second it stood among eight fields or more.
rows=''
if [ "${#newest[@]}" -gt 0 ]; then
  rows=$(awk -F '\t' '
    NF >= 8 && $1 ~ /^[0-9a-f]{40}$/ && $2 ~ /^[0-9]+$/ && $5 ~ /^[0-9]+$/' "${newest[@]}")
fi
if [ -z "$rows" ]; then
  printf 'newest-put: no row of a main has reached %s%s\n' "$folder" "$swept"
  exit 0
fi
awk -F '\t' -v now="$now" -v swept="$swept" '
  function clock(second) { return strftime("%H:%M:%SZ", second, 1) }
  $8 == "wide" {
    if ($5 > 0) {
      if ($5 > wide_put && $5 >= now - 21600) {
        wide_put = $5
        what = $10
        sub(/^wide rebuild: handed on /, "", what)
        sub(/ this store built:/, ":", what)
      }
    } else if ($10 ~ /^wide rebuild: the merge moved / && $2 > wide_merged && $2 >= now - 21600) {
      wide_merged = $2
      wide_main = $1
      why = $10
      sub(/^wide rebuild: the merge moved /, "", why)
    }
    next
  }
  {
    merged[$1] = $2
    last[$1 "\t" $7 "\t" $8] = ($10 ~ /^does not sign/) ? -1 : $5
  }
  END {
    for (key in last) {
      split(key, field, "\t")
      if (last[key] < 0) {
        if (merged[field[1]] >= now - 3600 && !((field[2] "\t" field[1]) in out)) {
          out[field[2] "\t" field[1]] = 1
          unsigned[field[2]]++
        }
      } else if (last[key] == 0) waits[field[1]] = 1
      else if (last[key] > latest[field[1]]) latest[field[1]] = last[key]
    }
    for (main in merged) {
      stood = (main in waits) ? 0 : latest[main]
      if (merged[main] >= now - 3600) {
        hour++
        if (stood > 0) {
          lag[++put] = stood - merged[main]
          if (stood - merged[main] <= 1200) fast++
        }
      }
      if (stood > 0 && (best == "" || merged[main] > merged[best])) {
        best = main
        best_stood = stood
      }
    }
    tail = ""
    if (wide_merged > 0 && wide_put < wide_merged)
      tail = sprintf("; wide rebuild NOT PUT YET (main %s, merged %s, %d min ago, moved %s)",
        substr(wide_main, 1, 12), clock(wide_merged), (now - wide_merged) / 60, why)
    else if (wide_put > 0)
      tail = sprintf("; wide rebuild put %s (%s)", clock(wide_put), what)
    machines = asorti(unsigned, who)
    for (at = 1; at <= machines; at++)
      tail = tail sprintf("; %s does not sign what it builds: counted out of %d of the hour\047s" \
        " mains", who[at], unsigned[who[at]])
    tail = tail swept
    if (best == "") {
      printf "newest-put: no main is put yet: none has all it handed on standing%s\n", tail
      exit
    }
    count = asort(lag)
    middle = count ? ", the middle lag " lag[int((count + 1) / 2)] " s" : ""
    printf "newest-put: newest main put %s, merged %s, its outputs stood %s", substr(best, 1, 12),
      clock(merged[best]), clock(best_stood)
    printf " (%d s after its merge), %d min ago; of %d mains merged in the last hour that a row",
      best_stood - merged[best], (now - best_stood) / 60, hour
    printf " names, %d put, %d inside twenty minutes%s%s\n", put, fast, middle, tail
  }' <<< "$rows"
