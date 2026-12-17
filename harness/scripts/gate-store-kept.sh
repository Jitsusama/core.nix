# shellcheck shell=bash
# What the merge gates' store keeps of the commits it names, and for how
# long. gate-objects.sh sources it, so every gate that reads the store
# says what it reads (gate_named), and merge-gate.sh tidies the store as
# its own work ends (gate_store_kept).
#
# Each fetch writes a ref of the store's own for the commit it brought
# (gate-objects.sh), and until 16 December 2026 none was ever taken away
# and nothing collected the store: every head a room ever judged stayed
# in it whole, landed or thrown away, and the store only grew. So the
# gate that writes them takes them away. A commit no gate has named in
# GATE_STORE_KEPT_DAYS goes, and what no commit the store still names
# holds is collected. Nothing that goes is lost: origin holds every
# commit still wanted, and a gate asked for one again fetches it again.
#
# A commit's days are counted from when a gate last named it, as its
# main or its head, rather than from when its ref was written. A head
# judged again is found held and never fetched anew, and a main that
# hasn't moved is every gate's main, so a ref's own age says nothing of
# whether a gate reads it now. Each gate names a commit before it reads
# whether the store holds it, which leaves an empty file named for the
# commit in gate_named_in, last written then. A gate's run lasts hours
# at the most, so one under way never finds a commit it named taken;
# and the run that tidies never takes a commit it named itself, its own
# main and head, whatever their files say. The newest main is always
# some run's own, so a later fetch has it to offer origin as had.
#
# The store's lock, gate_store_lock, holds the two apart. A tidy takes
# it whole, or leaves the store to a later run where another holds it.
# A gate naming a commit takes it shared, so it waits for a tidy under
# way and then reads the store as that tidy left it: a ref gone is one
# it fetches again. Naming before reading is what makes that hold: a
# tidy either sees the name, and keeps the commit, or ends before the
# gate reads.
#
# Collecting is git's own gc, which is told what the store names once,
# as it begins. A commit whose ref went stays in the store, by its
# objects, until a collection takes them, and a gate asked for it
# meanwhile is given its ref back without a fetch, since nothing is
# missing. Were that to happen while a collection ran, the ref would
# name objects the collection then took. So no collection runs while a
# commit a gate named in the last GATE_STORE_FETCHING_MINUTES has no
# ref yet, which is a gate between naming and holding, and none begins
# its fetch while one runs, since naming waits on the lock. A gate that
# waits GATE_STORE_WAITED_SECONDS for the lock and still has none reads
# the store regardless, as nothing here may stop a merge, and meets that
# only if the commit it names is one whose ref went days before.
#
# Nothing here refuses a head or fails a gate: where the store can't be
# read, the lock can't be had or git can't do what it is asked, every
# commit stays, and the next run tries again.

# How many days the store keeps a commit that no gate has named since.
GATE_STORE_KEPT_DAYS=14

# How many hours pass, at the least, between two collections of the
# store, and how long what no commit holds is left before one takes it:
# the commits a run makes of its own (folded, in gate-objects.sh) have
# no ref, and a run under way reads them.
GATE_STORE_COLLECTED_AFTER_HOURS=24

# How many minutes a commit named and not yet held counts as one a gate
# is fetching: twice the 90 minutes a room's gate is given.
GATE_STORE_FETCHING_MINUTES=180

# How many seconds a gate waits for a tidy under way before it reads
# the store regardless.
GATE_STORE_WAITED_SECONDS=300

# The gates' home and the store in it are gate-objects.sh's to name,
# before it sources this.
: "${gate_home:?gate-objects.sh, which sources this, sets it}"
: "${gate_store:?gate-objects.sh, which sources this, sets it}"
# Where each commit a gate named has its file, last written when it was
# last named.
gate_named_in=$gate_home/named
# What a tidy holds whole and a naming gate shared.
gate_store_lock=$gate_home/objects.lock
# Last written when the store was last collected.
gate_store_collected=$gate_home/collected
# The commits the last tidy took, written before any went.
gate_store_dropped=$gate_home/dropped
# The commits this shell's gate has named, which its own tidy never
# takes.
gate_named_here=()

# gate_named ID: says a gate is about to read the commit ID from the
# store, so no tidy takes it for fourteen days, and this run's never.
# gate_objects calls it before it reads whether the store holds its
# main and its head.
gate_named() {
  local id=$1
  [[ $id =~ ^[0-9a-f]+$ ]] || return 0
  gate_named_here+=("$id")
  (
    if command -v flock > /dev/null 2>&1; then
      flock -s -w "$GATE_STORE_WAITED_SECONDS" 8 || true
    fi
    mkdir -p "$gate_named_in" && touch "$gate_named_in/$id"
  ) 2> /dev/null 8> "$gate_store_lock" || true
}

# The commits the store names by a ref, a line each.
gate_store_names() {
  stored for-each-ref --format='%(refname:lstrip=3)' refs/gate/commits
}

# Whether the line $1 is among the lines of $2, compared whole.
gate_store_among() { grep -qxF -- "$1" <<< "$2"; }

# gate_store_drops GATE: takes from the store each commit no gate has
# named in GATE_STORE_KEPT_DAYS, but for those this run named itself,
# saying as GATE how many the store names and how many go before any
# goes. A commit held from before any was named is dated by its ref's
# own file, or by the file git packed its ref into, which was written
# no earlier than the ref was. It ends 1 where something couldn't be
# read or taken, and then nothing more is.
gate_store_drops() {
  local gate=$1 names mine old id from said total=0 going=() days=$GATE_STORE_KEPT_DAYS
  names=$(gate_store_names) || return 1
  mine=$(printf '%s\n' ${gate_named_here[@]+"${gate_named_here[@]}"})
  mkdir -p "$gate_named_in" || return 1
  while IFS= read -r id; do
    [[ $id =~ ^[0-9a-f]+$ ]] || continue
    total=$((total + 1))
    [[ ! -e $gate_named_in/$id ]] || continue
    from=$gate_store/refs/gate/commits/$id
    [[ -e $from ]] || from=$gate_store/packed-refs
    touch -r "$from" "$gate_named_in/$id" 2> /dev/null || touch "$gate_named_in/$id" || true
  done <<< "$names"
  old=$(cd "$gate_named_in" &&
    find . -maxdepth 1 -type f -mmin "+$((GATE_STORE_KEPT_DAYS * 24 * 60))") || return 1
  while IFS= read -r id; do
    id=${id#./}
    [[ -n $id ]] || continue
    if gate_store_among "$id" "$mine"; then continue; fi
    if gate_store_among "$id" "$names"; then
      going+=("$id")
    else
      # Named and never held, or left by a ref that went another way.
      rm -f -- "$gate_named_in/$id" || true
    fi
  done <<< "$old"
  said="$gate: the gates' store names $total commit(s)"
  if [[ ${#going[@]} == 0 ]]; then
    echo "$said, each named by a gate in the last $days days, so none goes"
    return 0
  fi
  # Said, and each written down, before any goes.
  said+=", and ${#going[@]} of them no gate has named in $days days: each goes,"
  said+=" listed in $gate_store_dropped, and is fetched again by the gate next asked for it"
  shown <<< "$said"
  printf '%s\n' "${going[@]}" > "$gate_store_dropped" || return 1
  if ! said=$(printf 'delete refs/gate/commits/%s\n' "${going[@]}" |
    stored update-ref --stdin 2>&1); then
    shown <<< "$said" >&2
    echo "$gate: git couldn't take them from the store, so each stays; above says why." >&2
    return 1
  fi
  for id in "${going[@]}"; do rm -f -- "$gate_named_in/$id" || true; done
}

# gate_store_collects GATE: has git collect the store of what no commit
# it names holds and nothing wrote in GATE_STORE_COLLECTED_AFTER_HOURS,
# where that long has passed since it last did and no gate is between
# naming a commit and holding it. A store never collected counts from
# when it was made, by the HEAD git wrote then and nothing writes
# since: a new store holds only what its first fetch brought, packed
# already, and packing a repository's whole history over again as
# every first run ends would buy nothing.
gate_store_collects() {
  local gate=$1 names young id said hours=$GATE_STORE_COLLECTED_AFTER_HOURS
  if [[ ! -e $gate_store_collected ]]; then
    touch -r "$gate_store/HEAD" "$gate_store_collected" 2> /dev/null || return 0
  fi
  said=$(find "$gate_store_collected" -mmin "+$((hours * 60))") || return 0
  [[ -n $said ]] || return 0
  names=$(gate_store_names) || return 0
  young=$(cd "$gate_named_in" &&
    find . -maxdepth 1 -type f -mmin "-$GATE_STORE_FETCHING_MINUTES") || return 0
  while IFS= read -r id; do
    id=${id#./}
    [[ -n $id ]] || continue
    if ! gate_store_among "$id" "$names"; then
      said="a gate is fetching a commit it named"
      echo "$gate: $said, so the gates' store is collected at a later run"
      return 0
    fi
  done <<< "$young"
  if ! said=$(stored gc --quiet --prune="$hours.hours.ago" 2>&1); then
    shown <<< "$said" >&2
    said="git couldn't collect the gates' store, so a later run tries again"
    echo "$gate: $said; above says why." >&2
    return 0
  fi
  touch "$gate_store_collected" || true
  said="the gates' store is collected of what no commit it names holds"
  echo "$gate: $said and nothing wrote in $hours hours"
}

# gate_store_kept GATE: tidies the store as GATE's own work ends: takes
# the commits no gate has named in a fortnight, never those this run
# named, its own main and head, then collects the store where a day has
# passed. It holds the store's lock for all of it, and where another
# holds the lock, or the machine has no flock to take it by, it leaves
# the store as it is. It always ends 0.
gate_store_kept() {
  local gate=$1
  command -v flock > /dev/null 2>&1 && command -v find > /dev/null 2>&1 || return 0
  made || return 0
  (
    if ! flock -n 8; then
      echo "$gate: another gate holds the store's lock, so this one leaves the store as it is"
      exit 0
    fi
    gate_store_drops "$gate" || exit 0
    gate_store_collects "$gate"
  ) 8> "$gate_store_lock" || true
}
