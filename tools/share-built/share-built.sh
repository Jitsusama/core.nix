# shellcheck shell=bash
# What this store built of all that a kept main's checks build on, handed
# to a command that puts it where other machines fetch it.
#
# A gate on a machine that holds none of its base's outputs builds them
# before its own: on 13 December a head that moved nothing of mycelium
# built for 934 s, 922 of them main's own mycelium, which other machines
# had built already, where the same folder's gate with them held built
# for 49 s. Nothing put one machine's build of main where another fetches.
#
#   bash tools/share-built/share-built.sh MAIN -- PUSH [WORD...]
#   bash tools/share-built/share-built.sh --build MAIN -- PUSH [WORD...]
#
# MAIN is a commit whose checks changed-checks kept here, as a gate's base
# or a keeper's main. This takes every derivation one that record names
# builds on, itself or through what it builds on, named there or not,
# which is what a later gate would build before its own: a package a
# check builds on, a crate built apart or a unit's file beneath it, never
# a check nothing reads. Until 15 December it took only those the record
# names, and of 202 derivations one gate built on a lent machine 61 were
# its base's own, 43 of them such unnamed ones no machine ever handed on.
# With --build it first builds those the record names that the store
# lacks, as a keeper does for the newest main, whose builds make what
# lies beneath them. It then runs PUSH with, as its last words, each of
# their outputs this store built itself and hasn't handed on before, a
# few at once. Three kinds are left out: a download, which a derivation
# naming the hash of what it makes is, since it lies where it was fetched
# from and one fetched with a credential stays with the machine that
# holds the credential; an output of more than 256 MiB of its own,
# which a disk image or a folder of dependencies is and a package isn't;
# and an output whose closure holds such a one, which a PUSH that packs
# what an output refers to would pack with it.
#
# It ends 0 whatever PUSH or the store does, and says one line of what
# was handed on or why nothing was, how many it left out for their
# size or their closure's where any, and the seconds it took to ask the
# store of their closures: no gate waits on it and none fails
# by it. A path PUSH carried is kept in a file under the state folder
# and never handed on twice; one it didn't carry goes again at a later
# run.
#
#   bash tools/share-built/share-built.sh --bound FOLDER
#   bash tools/share-built/share-built.sh --bound FOLDER -- TAKE [WORD...]
#
# Nothing took away what PUSH put: on 17 December the folder one
# machine's PUSH packed into held 421,730 MiB eleven hours after it was
# begun, and no run of this or of PUSH ever removed a file of it. With
# --bound it bounds a folder PUSH filled, packed as nix packs a file
# cache, a narinfo for each path and its nar under nar/. What a main
# names is every path its record's derivations build on and every output
# of those, which holds all an output handed on for it can refer to. A
# narinfo goes once no main kept here within twelve hours names its path,
# and its path is struck from what was handed on, so a later main that
# builds it hands it on again; one whose nar the folder lacks goes
# whoever names it, since nothing can fetch through it. A nar goes only
# once no narinfo has named it for two hours, at a later run than its
# narinfo's, so a machine that read the narinfo still finds the nar: nix
# holds what it read of a file cache for one run of its own, and the
# longest build a gate asks for is stopped at an hour. A path taken that
# a gate wants is built again by that gate.
#
# It removes nothing itself. Given no TAKE it says, in one line, how
# many narinfos and nars would go, their MiB and when the oldest and
# newest of the narinfos were written, and takes nothing. Given one it
# runs TAKE with the files that go as its last words, many at once, and
# holds as gone those of a run that ended 0: rm -f -- where the folder
# is its own, or a command that asks whoever may remove them. It takes
# nothing where no main was kept within the hours, or where none kept
# names anything in the folder, which reads as a keeper stopped or
# another store's folder rather than a store to empty.
#
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.
set -euo pipefail

usage() {
  printf '%s\n' "✕ share-built $1" \
    "  try  bash tools/share-built/share-built.sh --help" >&2
  exit 64
}

build=''
bounds=''
case ${1:-} in
-h | --help)
  cat << 'EOF'
share-built  what this store built of a kept main, handed on to others

EXAMPLES
  bash tools/share-built/share-built.sh MAIN -- PUSH             after a gate
  bash tools/share-built/share-built.sh --build MAIN -- PUSH     at a keeper
  bash tools/share-built/share-built.sh --bound FOLDER           what would go
  bash tools/share-built/share-built.sh --bound FOLDER -- TAKE   and it goes

EXIT
  0 handed on, or nothing to hand on, or PUSH failed: one line says which
  0 listed, or took, or took nothing, or TAKE failed: one line says which
  64 asked wrongly
EOF
  exit 0
  ;;
--build)
  build=yes
  shift
  ;;
--bound)
  bounds=yes
  shift
  ;;
*) ;;
esac
main=''
folder=''
push=()
take=()
if [ -n "$bounds" ]; then
  # The folder is named whole and without a space, since what stands in
  # it is kept, a line each, as a time and a file.
  folder=${1:-}
  if [[ ! $folder =~ ^/[^[:space:]]+$ ]] || [ ! -d "$folder" ]; then
    usage "takes, after --bound, a folder that stands, named from / with no space"
  fi
  folder=${folder%/}
  shift
  if [ "$#" -gt 0 ]; then
    [ "$1" = -- ] || usage "takes -- between the folder and the command"
    shift
    [ "$#" -gt 0 ] || usage "takes a command after --"
    take=("$@")
  fi
  nothing='took nothing'
else
  main=${1:-}
  [[ $main =~ ^[0-9a-f]{40}$ ]] || usage "takes a commit's whole name, then -- and a command"
  [ "${2:-}" = -- ] || usage "takes -- between the commit and the command"
  shift 2
  [ "$#" -gt 0 ] || usage "takes a command after --"
  push=("$@")
  nothing='handed on nothing'
fi
short=${main:0:12}

# How long the pushes of one run and a keeper's build may take, in
# seconds, how many outputs PUSH is handed at once, and the largest
# output handed on, in MiB, which a caller sets otherwise in its
# environment.
within=${SHARE_BUILT_WITHIN:-120}
builds_within=${SHARE_BUILT_BUILDS_WITHIN:-1800}
at_once=${SHARE_BUILT_AT_ONCE:-8}
largest=${SHARE_BUILT_LARGEST:-256}
# For a folder bound: how long after a main was kept what it names
# stays, in hours, how long a nar no narinfo names stands before it
# goes, in seconds, and how many files TAKE is handed at once. One run
# may bound a folder no machine fetches from in fewer hours than one
# they do, at no cost to a gate; what mains named is kept for a day, so
# the hours are a day's at the most.
hours=${SHARE_BUILT_BOUND_HOURS:-12}
nar_after=${SHARE_BUILT_BOUND_NAR_AFTER:-7200}
taken_at_once=${SHARE_BUILT_BOUND_AT_ONCE:-256}
for bound in "$within" "$builds_within" "$at_once" "$largest" "$hours" "$nar_after" \
  "$taken_at_once"; do
  [[ $bound =~ ^[1-9][0-9]*$ ]] ||
    usage "takes whole numbers above 0 as its SHARE_BUILT_ bounds, not $bound"
done
# Nine digits of MiB are what the shell's sums hold as bytes many times
# over, and more than any store.
[ "${#largest}" -le 9 ] ||
  usage "takes a largest size of nine digits of MiB at most, not $largest"
if [ "${#hours}" -gt 2 ] || [ "$hours" -gt 24 ]; then
  usage "takes 24 hours at the most as SHARE_BUILT_BOUND_HOURS, not $hours"
fi
[ "${#nar_after}" -le 9 ] ||
  usage "takes nine digits of seconds at most as SHARE_BUILT_BOUND_NAR_AFTER, not $nar_after"

# One line, and the end: nothing here fails its caller, a step of its
# own that fails among it.
said() {
  printf 'share-built: %s\n' "$*"
  exit 0
}
trap 'said "$nothing: a step of its own ended $? at line $LINENO"' ERR

# Asks the store of the paths on its standard input, a line each, with
# the words given. A store that never answers is left after a minute,
# however many times xargs runs the words for a list too long for one,
# where the longest ask, of all that lies beneath some 1600 checks, took
# under 11 s with every other on 15 December.
ask=(timeout --kill-after=10 60 xargs -r -d '\n')
asked() {
  sed '/^$/d' | "${ask[@]}" "$@"
}

home=${HOME:-}
system=${SHARE_BUILT_SYSTEM:-x86_64-linux}
records=${XDG_CACHE_HOME:-$home/.cache}/changed-checks
state=${XDG_STATE_HOME:-$home/.local/state}/share-built
handed=$state/handed-on

if [ -n "$bounds" ]; then
  [ -d "$records" ] || said "took nothing: no main's checks are kept here ($records)"
  # What the bound keeps of its own, beside what was handed on: the last
  # time a main named each path, as its time and what a store path's name
  # opens with, a line each; the records whose names are in it; and each
  # nar no narinfo names, with when that was first seen. The store is
  # asked of a record once, soon after it is kept, since the store
  # collects: of the 1,703 derivations a record three minutes old named
  # on 17 December it held 1,353, and of one nine days old 915 of 1,598.
  names=$state/named
  folded=$state/folded
  going=$state/going
  mkdir -p "$state"
  touch "$handed" "$names" "$folded" "$going"
  # One run at a time bounds, whichever folder: each writes those three.
  exec 8> "$state/bounding"
  flock --timeout "$within" 8 ||
    said "took nothing: another share-built bounds a folder, and didn't end within $within s"
  now=$(date +%s)
  since=$((now - hours * 3600))
  day=$((now - 86400))

  # Each record kept within the hours and not yet asked of is asked of
  # the store, those kept in one hour together and timed as the newest
  # of them, so a first run's day of records is a few asks and not one a
  # record: all their derivations the store still holds build on, and
  # those outputs. It is done twice: before the lock a run that hands on
  # holds, since a first run's asks take minutes that run shouldn't wait
  # out, and again under it, for a record kept meanwhile, whose main may
  # have handed on already. No run hands on from then until this ends,
  # so nothing is packed into the folder between what is read of it and
  # what is taken.
  mains=0
  for turn in ahead locked; do
    if [ "$turn" = locked ]; then
      exec 9> "$state/lock"
      flock --timeout "$within" 9 ||
        said "took nothing: another share-built hands this store's outputs on, and didn't" \
          "end within $within s"
    fi
    found=$(find "$records" -maxdepth 1 -type f -name "*-$system.json" -newermt "@$day" \
      -printf '%Ts %f\n')
    kept=$(grep -E "^[0-9]+ [0-9a-f]{40}-$system\.json$" <<< "$found" | sort -n || true)
    mains=$(awk -v since="$since" '$1 >= since' <<< "$kept" | grep -c . || true)
    [ "$mains" -gt 0 ] || said "took nothing: no main's checks were kept here in the last $hours h"
    fresh=$({
      sed 's/^/asked /' "$folded"
      awk '{ print "kept", $0 }' <<< "$kept"
    } | awk -v since="$since" '
      $1 == "asked" { done[$2] = 1 }
      $1 == "kept" && NF == 3 && $2 >= since && !($3 in done) { print $2, $3 }')
    if [ -z "$fresh" ]; then continue; fi
    kept_in=$(awk '{ print int($1 / 3600) }' <<< "$fresh" | sort -u)
    while IFS= read -r hour; do
      together=$(awk -v hour="$hour" 'int($1 / 3600) == hour' <<< "$fresh")
      newest=$(tail -n 1 <<< "$together" | cut -d ' ' -f 1)
      together=$(cut -d ' ' -f 2 <<< "$together")
      mapfile -t files <<< "$together"
      recorded=$(cd "$records" &&
        grep -ohE '"/[A-Za-z0-9+._?=/-]+\.drv"' -- "${files[@]}" | tr -d '"' | sort -u || true)
      stands=$(
        while IFS= read -r derivation; do
          if [ -f "$derivation" ]; then printf '%s\n' "$derivation"; fi
        done <<< "$recorded"
      )
      if [ -n "$stands" ]; then
        rested_on=$(asked nix-store --query --requisites <<< "$stands")
        made=$(grep '\.drv$' <<< "$rested_on" | asked nix-store --query --outputs)
        printf '%s\n' "$rested_on" "$made" |
          sed -n "s|.*/\([^/-]\{1,\}\)-.*|$newest \1|p" >> "$names"
      fi
      printf '%s\n' "${files[@]}" >> "$folded"
    done <<< "$kept_in"
    # Each path once, at the last time a main named it, and nothing of
    # more than a day ago, which no run's hours reach.
    sort -k 2,2 -k 1,1nr "$names" | awk -v day="$day" '$1 >= day && !seen[$2]++' > "$names.next"
    mv "$names.next" "$names"
    grep -xFf <(cut -d ' ' -f 2 <<< "$kept") "$folded" > "$folded.next" || true
    mv "$folded.next" "$folded"
  done

  # The folder's narinfos are listed before its nars, so one put there
  # between the two, its nar first as nix and PUSH put them, is seen
  # with its nar; then each narinfo is read for its path and its nar.
  listed=$(find "$folder" -maxdepth 1 -type f -name '*.narinfo' -printf '%Ts %s %f\n')
  infos=$(grep -E '^[0-9]+ [0-9]+ [0-9a-z]+\.narinfo$' <<< "$listed" || true)
  [ -n "$infos" ] || said "took nothing: $folder holds no narinfo"
  nars=''
  if [ -d "$folder/nar" ]; then
    listed=$(find "$folder/nar" -maxdepth 1 -type f -printf '%Ts %s nar/%f\n')
    nars=$(grep -E '^[0-9]+ [0-9]+ nar/[0-9a-z]+\.nar(\.[0-9a-z]+)?$' <<< "$listed" || true)
  fi
  read_of=$(cd "$folder" && cut -d ' ' -f 3 <<< "$infos" |
    asked grep -HE '^(URL|StorePath): ' | sed 's/^\([0-9a-z]*\.narinfo\):/\1 /')

  # What goes and what stays, a line each with what it is first. I: a
  # narinfo that goes, with its bytes, when it was written and its path;
  # one that names no nar this can read stays, and holds no nar. W: a nar
  # that goes once the narinfos that go are gone, since none that stays
  # names it. N: a nar to take now, which no narinfo standing names and
  # none has for the seconds set. G: a nar no narinfo standing names,
  # with when that was first seen, which is now where it wasn't kept;
  # another folder's are kept as they are. T: how many narinfos stand,
  # the bytes of all that stands, and how many a kept main names.
  decided=$(
    {
      sed 's/^/n /' "$names"
      awk '{ print "i", $0 }' <<< "$infos"
      awk '{ print "r", $0 }' <<< "$nars"
      awk '{ print "u", $0 }' <<< "$read_of"
      sed 's/^/g /' "$going"
    } | awk -v since="$since" -v now="$now" -v after="$nar_after" -v folder="$folder" '
      $1 == "n" && $2 >= since { named[$3] = 1 }
      $1 == "i" && NF == 4 { sub(/\.narinfo$/, "", $4); written[$4] = $2; bytes[$4] = $3 }
      $1 == "r" && NF == 4 { nar[$4] = $3 }
      $1 == "u" && NF == 4 {
        sub(/\.narinfo$/, "", $2)
        if ($3 == "URL:") url[$2] = $4; else path[$2] = $4
      }
      $1 == "g" && NF == 3 { marked[$3] = $2 }
      END {
        for (hash in written) {
          all++
          total += bytes[hash]
          if (hash in named) known++
          packed = url[hash]
          if (packed !~ /^nar\/[0-9a-z]+\.nar(\.[0-9a-z]+)?$/) continue
          if (packed in nar) pointed[packed] = 1
          if ((packed in nar) && (hash in named)) {
            holds[packed] = 1
            continue
          }
          print "I", hash ".narinfo", bytes[hash], written[hash], (hash in path ? path[hash] : "-")
        }
        for (packed in nar) {
          total += nar[packed]
          if (!(packed in holds)) print "W", packed, nar[packed]
          if (packed in pointed) continue
          file = folder "/" packed
          first = file in marked ? marked[file] : now
          if (first <= now - after) print "N", packed, nar[packed], 0, "-"
          else print "G", first, file
        }
        for (file in marked) if (index(file, folder "/") != 1) print "G", marked[file], file
        print "T", all + 0, total + 0, known + 0
      }'
  )
  stands=$(grep '^T ' <<< "$decided")
  read -r _ all total known <<< "$stands"
  [ "$known" -gt 0 ] ||
    said "took nothing: no main kept in the last $hours h names anything of $folder, which" \
      "reads as another store's folder"
  by="named within $hours h by a main of the $mains kept"

  if [ "${#take[@]}" = 0 ]; then
    goes=$(awk '
      $1 == "I" {
        narinfos++
        bytes += $3
        if (!oldest || $4 < oldest) oldest = $4
        if ($4 > newest) newest = $4
      }
      $1 == "W" { nars++; bytes += $3 }
      END { print narinfos + 0, nars + 0, bytes + 0, oldest + 0, newest + 0 }' <<< "$decided")
    read -r narinfos_go nars_go bytes_go oldest newest <<< "$goes"
    stay="$((all - narinfos_go)) narinfos and $(((total - bytes_go + 524288) / 1048576)) MiB"
    [ "$((narinfos_go + nars_go))" -gt 0 ] ||
      said "would take nothing of $folder: $stay stay, $by"
    written=''
    if [ "$narinfos_go" -gt 0 ]; then
      oldest=$(date -u -d "@$oldest" '+%H:%MZ %-d %b')
      newest=$(date -u -d "@$newest" '+%H:%MZ %-d %b')
      written=", written $oldest to $newest"
    fi
    said "would take $narinfos_go narinfos and $nars_go nars of $folder," \
      "$(((bytes_go + 524288) / 1048576)) MiB$written; $stay would stay, $by"
  fi

  # The nars first, so none goes at the run that takes its narinfo, then
  # the narinfos, many at once and within the seconds a run's pushes are
  # given. What a TAKE that fails was handed stays for a later run.
  files=()
  goes=$(grep -E '^[NI] ' <<< "$decided" | sort -s -r -k 1,1 || true)
  if [ -n "$goes" ]; then mapfile -t files <<< "$goes"; fi
  ends=$((SECONDS + within))
  offered=0
  took_narinfos=0
  took_nars=0
  took_bytes=0
  struck=()
  gone=()
  why=''
  while [ "$offered" -lt "${#files[@]}" ]; do
    left=$((ends - SECONDS))
    if [ "$left" -le 0 ]; then
      why="${take[0]} didn't end within $within s"
      break
    fi
    part=("${files[@]:offered:taken_at_once}")
    offered=$((offered + ${#part[@]}))
    words=()
    for entry in "${part[@]}"; do
      read -r _ file _ <<< "$entry"
      words+=("$folder/$file")
    done
    status=0
    timeout --kill-after=10 "$left" "${take[@]}" "${words[@]}" < /dev/null >&2 || status=$?
    if [ "$status" = 0 ]; then
      for entry in "${part[@]}"; do
        read -r kind file size _ path <<< "$entry"
        took_bytes=$((took_bytes + size))
        if [ "$kind" = I ]; then
          took_narinfos=$((took_narinfos + 1))
          struck+=("$path")
        else
          took_nars=$((took_nars + 1))
          gone+=("$folder/$file")
        fi
      done
    elif [ "$SECONDS" -lt "$ends" ]; then
      why="${take[0]} ended $status"
    else
      why="${take[0]} didn't end within $within s"
    fi
  done

  # A path whose narinfo went is struck from what was handed on, so the
  # next main that names it hands it on again. Nothing is written where
  # grep itself fails, which would strike them all.
  if [ "${#struck[@]}" -gt 0 ]; then
    status=0
    grep -vxFf <(printf '%s\n' "${struck[@]}") "$handed" > "$handed.struck" || status=$?
    if [ "$status" -le 1 ]; then mv "$handed.struck" "$handed"; fi
  fi
  # A nar due that TAKE left is due again at the next run, as first seen
  # so long ago that no seconds set hold it.
  {
    printf 'gone %s\n' "${gone[@]}"
    awk '$1 == "G" { print $2, $3 }' <<< "$decided"
    awk -v folder="$folder" '$1 == "N" { print 0, folder "/" $2 }' <<< "$decided"
  } | awk '$1 == "gone" { gone[$2] = 1; next } !($2 in gone)' > "$going.next"
  mv "$going.next" "$going"
  waiting=$(grep -cF " $folder/" "$going" || true)

  stay="$((all - took_narinfos)) narinfos and $(((total - took_bytes + 524288) / 1048576)) MiB"
  line="took $took_narinfos narinfos and $took_nars nars of $folder,"
  line+=" $(((took_bytes + 524288) / 1048576)) MiB; $stay stay, $by"
  if [ "$waiting" -gt 0 ]; then
    line+="; $waiting nars no narinfo names go once $nar_after s have passed"
  fi
  if [ -n "$why" ]; then
    left=$((${#files[@]} - took_narinfos - took_nars))
    line+="; $why for $left files, which stay for a later run"
  fi
  said "$line"
fi

record=$records/$main-$system.json
[ -r "$record" ] ||
  said "handed on nothing: no record of $short's $system checks is kept here ($record)"

# One run at a time reads and writes what was handed on, so two gates
# ending together don't both push the same outputs, and none pushes into
# a folder while a run bounds it.
mkdir -p "$state"
touch "$handed"
exec 9> "$state/lock"
flock --nonblock 9 ||
  said "handed on nothing: another share-built hands this store's outputs on now"

# The record is one JSON object of check names to derivations. Only what
# a store path is spelt with is read as one, and each is held to a file
# the store has, so nothing the record says reaches the store as a word
# of another kind.
recorded=$(grep -oE '"/[A-Za-z0-9+._?=/-]+\.drv"' "$record" | tr -d '"' | sort -u || true)
named=$(
  while IFS= read -r derivation; do
    if [ -f "$derivation" ]; then printf '%s\n' "$derivation"; fi
  done <<< "$recorded"
)
[ -n "$named" ] ||
  said "handed on nothing: this store holds none of the derivations $short's record names"

# All that one of them builds on: what they refer to, and all that
# builds on, the record's own among it or not. Three asks of the store
# for them all, where asking each who refers to it took 90 ms apiece.
referred=$(asked nix-store --query --references <<< "$named")
inputs=$(grep '\.drv$' <<< "$referred" | sort -u || true)
rested_on=$(asked nix-store --query --requisites <<< "$inputs")
beneath=$(grep '\.drv$' <<< "$rested_on" | sort -u || true)
[ -n "$beneath" ] ||
  said "handed on nothing: none of the derivations $short's record names builds on another"

# A keeper builds those of them the record names, as it did before
# this took what lies beneath: their builds make what they rest on.
# What only a check nothing builds on rests on, no keeper builds, and
# the gate that builds it hands it on.
built_on=$(grep -xFf <(printf '%s\n' "$named") <<< "$beneath" || true)
if [ -n "$build" ] && [ -n "$built_on" ]; then
  # A keeper builds the newest main alone, so a build is given half an
  # hour, past which a newer main is likelier to be asked for than this
  # one; mycelium, the longest, built in 922 s beside six others.
  mapfile -t installables <<< "$built_on"
  timeout --kill-after=10 "$builds_within" \
    nix build --no-link --keep-going "${installables[@]/%/^*}" < /dev/null >&2 ||
    printf 'share-built: not all of %s built (nix build ended %s); what did is handed on\n' \
      "$short" "$?" >&2
fi

# A download is left out: its derivation opens with the one output it
# makes and, third of that output's words, the kind of hash it names,
# which is empty for all a build makes. Nix marks a download this store
# made as built here like any build, so that mark can't tell them. One
# that can't be read is left out with them.
download='^Derive\(\[\("[^"]*","[^"]*","[^"]+"'
made=$(
  while IFS= read -r derivation; do
    opening=''
    if [ ! -r "$derivation" ]; then continue; fi
    IFS= read -r -n 600 opening < "$derivation" || true
    if [[ ! $opening =~ $download ]]; then printf '%s\n' "$derivation"; fi
  done <<< "$beneath"
)

# Their outputs the store holds, and of those the ones it built itself:
# what it fetched lies where it was fetched from already. Nix says each
# path, its bytes, and then how it is signed.
outputs=$(asked nix-store --query --outputs <<< "$made" | sort -u)
lacked=$(asked nix-store --check-validity --print-invalid -- <<< "$outputs")
held=$(grep -vxFf <(printf '%s\n' "$lacked") <<< "$outputs" || true)
sized=$(asked nix path-info --size --sigs <<< "$held" |
  awk '{ for (word = 3; word <= NF; word++) if ($word == "ultimate") print $2, $1 }')
# One past the largest size, by its own bytes, is left out and counted:
# the checks build on disk images and whole folders of dependencies,
# which no gate fetches and which would fill the place other machines
# fetch from.
most=$((largest * 1024 * 1024))
built=$(awk -v most="$most" '$1 <= most { print $2 }' <<< "$sized")
over=$(awk -v most="$most" '$1 > most' <<< "$sized" | wc -l)
left_out=''
if [ "$over" -gt 0 ]; then left_out=", leaving out $over past $largest MiB"; fi
unsent=$(grep -vxFf "$handed" <<< "$built" | grep . || true)
[ -n "$unsent" ] ||
  said "handed on nothing: this store built nothing of $short's that it hasn't" \
    "handed on$left_out"

# One whose closure holds an output past the largest size is left out
# and counted as well. A PUSH that packs what an output refers to packs
# the large one with it: on 16 December two outputs of 356 and 1,472
# bytes, each referring to a disk image of 22 GiB, had the pair of images
# packed for about every main, 403,000 MiB in eleven hours that nothing
# carried or read. And where others fetch from, such an output is no use
# to a machine that lacks the large one: its substitute fails on the
# missing reference, so the machine builds both, as it does with the
# output left out. Two asks of the store for them all, since this runs
# after every main: each path their closures hold with its bytes, and
# all that refers to those past the size, themselves among it. Where
# the store answers neither, none is handed on: one handed on unasked is
# how the images were packed. Neither list holds an empty line, so each
# ask is made with asked's own words, whose failing is read here.
asking=$SECONDS
unasked=''
reaching=''
closures=$("${ask[@]}" nix path-info --recursive --size <<< "$unsent") || unasked=yes
giants=$(awk -v most="$most" '$2 > most { print $1 }' <<< "$closures")
if [ -z "$unasked" ] && [ -n "$giants" ]; then
  reaching=$("${ask[@]}" nix-store --query --referrers-closure <<< "$giants") || unasked=yes
fi
count=$(wc -l <<< "$unsent")
[ -z "$unasked" ] ||
  said "handed on nothing: the store didn't say what the closures of $short's $count outputs" \
    "hold, so none is handed on$left_out"
fit=$(grep -vxFf <(printf '%s\n' "$reaching") <<< "$unsent" || true)
held_back=$((count - $(grep -c . <<< "$fit" || true)))
if [ "$held_back" -gt 0 ]; then
  left_out="${left_out:-, leaving out}${left_out:+ and} $held_back whose closure holds an"
  left_out+=" output past $largest MiB"
fi
left_out+="; closures asked in $((SECONDS - asking)) s"
[ -n "$fit" ] ||
  said "handed on nothing: this store built nothing of $short's that it hasn't" \
    "handed on$left_out"
mapfile -t shared <<< "$fit"
count=${#shared[@]}

# 120 s is the bound set on 13 December for one main's push: past it
# the push is dropped for that main and said, never waited on. The
# outputs go a few at a time and each part PUSH carried is kept as handed
# on, so a store with more to hand on than the bound carries, as one
# running this for the first time has, hands the rest on at its next
# runs, where one push of them all would be dropped whole each time. A
# part PUSH fails is passed over, so one path it can't carry holds back
# only the few handed on with it.
ends=$((SECONDS + within))
carried=0
offered=0
why=''
while [ "$offered" -lt "$count" ]; do
  left=$((ends - SECONDS))
  if [ "$left" -le 0 ]; then
    why="${push[0]} didn't end within $within s"
    break
  fi
  part=("${shared[@]:offered:at_once}")
  offered=$((offered + ${#part[@]}))
  status=0
  timeout --kill-after=10 "$left" "${push[@]}" "${part[@]}" < /dev/null >&2 || status=$?
  if [ "$status" = 0 ]; then
    printf '%s\n' "${part[@]}" >> "$handed"
    carried=$((carried + ${#part[@]}))
  elif [ "$SECONDS" -lt "$ends" ]; then
    why="${push[0]} ended $status"
  else
    why="${push[0]} didn't end within $within s"
  fi
done
[ -n "$why" ] || said "handed on $count of $short's outputs this store built$left_out"
said "handed on $carried of $short's $count outputs this store built; $why, so the rest are" \
  "dropped until a later run$left_out"
