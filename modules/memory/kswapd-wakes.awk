# Counts the kernel's kswapd events for kswapd-wakes.sh, which says what a
# line holds. Given a file it says the file's one line; given none it
# reads the events as they come and says a line as each spell ends, and
# what it has counted when they end.
#
# usage: gawk -v asked=EVENT -v ran=EVENT -v failed=EVENT -v every=SECONDS
#   --file kswapd-wakes.awk [FILE]
#
# One event's line, as the kernel prints it:
#   comm-pid [cpu] flags stamp: event: nid=0 order=7 gfp_flags=...
# The fields are read from the event's own part, after the last place an
# event's name can stand, and the program's name from what is left once
# the pid, the cpu, the flags and the stamp are taken off its end: a name
# may hold spaces, dashes and colons.

# Keys in their own order, runs of digits by their value: ten after nine.
function natural(a, b,    m, n) {
  while (a != "" && b != "") {
    if (a ~ /^[0-9]/ && b ~ /^[0-9]/) {
      match(a, /^[0-9]+/)
      m = substr(a, 1, RLENGTH)
      a = substr(a, RLENGTH + 1)
      match(b, /^[0-9]+/)
      n = substr(b, 1, RLENGTH)
      b = substr(b, RLENGTH + 1)
      if (m + 0 != n + 0) return m + 0 < n + 0 ? -1 : 1
    } else {
      m = substr(a, 1, 1)
      n = substr(b, 1, 1)
      if (m != n) return BYTE[m] < BYTE[n] ? -1 : 1
      a = substr(a, 2)
      b = substr(b, 2)
    }
  }
  return a == b ? 0 : (a == "" ? -1 : 1)
}

# Whether one key of a map comes before another: the more frequent first
# where that is asked, and otherwise, and among equals, the keys' own order.
function comes_first(map, a, b, frequent) {
  if (frequent && map[a] + 0 != map[b] + 0) return map[a] + 0 > map[b] + 0
  return natural(a, b) < 0
}

# The first `most` of a map's keys in order, into `sorted`, and how many
# that is. Each is picked from those left, so naming eight of hundreds
# costs eight passes over them and not a sort of them all.
function ordered(map, sorted, frequent, most,    key, pool, n, i, j, best) {
  split("", sorted)
  split("", pool)
  n = 0
  for (key in map) pool[++n] = key
  if (most > n) most = n
  for (i = 1; i <= most; i++) {
    best = i
    for (j = i + 1; j <= n; j++) {
      if (comes_first(map, pool[j], pool[best], frequent)) best = j
    }
    sorted[i] = pool[best]
    pool[best] = pool[i]
  }
  return most
}

# A program's name as a reader can trust it: every byte outside plain
# letters, digits and `._-` shown as its escape, so a name can't forge a
# second line or a word of this one.
function plain(name,    i, byte, out) {
  out = ""
  for (i = 1; i <= length(name); i++) {
    byte = substr(name, i, 1)
    out = out (byte ~ /^[A-Za-z0-9._-]$/ ? byte : sprintf("\\x%02x", BYTE[byte]))
  }
  return out == "" ? "?" : out
}

function take(line,    count, head, rest, event, comm, pid, nameless, order, flags, key) {
  # The kernel's own line for events its buffer dropped, whole. An event's
  # line opens with a name of fifteen bytes at most and then a pid, and
  # the shortest such line is longer than that, so no name can make one.
  if (line ~ /^CPU:[0-9]+ \[LOST( [0-9]+)? EVENTS\]$/) {
    count = line
    sub(/^CPU:[0-9]+ \[LOST ?/, "", count)
    sub(/ ?EVENTS\]$/, "", count)
    if (count == "") {
      lost += 1
      atleast = "at least "
    } else {
      lost += count
    }
    return
  }
  # Only these events are on, so a line holding none is one this can't
  # read: counted, since its silence would read as kswapd never woken.
  if (!match(line, /.*: mm_vmscan_/)) {
    unread++
    return
  }
  head = substr(line, 1, RLENGTH - length(": mm_vmscan_"))
  rest = "mm_vmscan_" substr(line, RLENGTH + 1)
  event = rest
  sub(/:.*/, "", event)
  # A head that isn't a program's, as a line written into the instance
  # by hand has: its event still counts, under no name. Where the kernel
  # has no name for the waker its own word stands for one, and the wake
  # waits for the spell's end under its pid (settle() says what it is
  # said by then). A pid owed a name takes the first one a later line
  # of the spell gives it.
  comm = "?"
  nameless = 0
  if (match(head, before)) {
    comm = substr(head, 1, RSTART - 1)
    pid = substr(head, RSTART + 1)
    sub(/^[[:space:]]*/, "", comm)
    sub(/[^0-9].*$/, "", pid)
    if (comm == "<...>") {
      nameless = 1
    } else {
      comm = plain(comm)
      if (pid in owed && owed[pid] == "") owed[pid] = comm
    }
  }
  order = "?"
  if (match(rest, /order=[0-9]+/)) order = substr(rest, RSTART + 6, RLENGTH - 6)
  if (event == asked) {
    flags = ""
    if (match(rest, /gfp_flags=[A-Za-z0-9_|]+/)) flags = substr(rest, RSTART + 10, RLENGTH - 10)
    sizes["order " order]++
    # Past the pids said apart, a waker with no name is one of the
    # others: a machine starting programs by the hundred would else
    # take every key a named waker could have had.
    if (nameless && !(pid in owed) && length(owed) >= apart) {
      nameless = 0
      comm = "other pids"
    }
    if (nameless) {
      key = pid SUBSEP order SUBSEP flags
      if (key in waits) {
        waits[key]++
      } else if (length(asks) + length(waits) < kept) {
        waits[key] = 1
        if (!(pid in owed)) owed[pid] = ""
      } else {
        past++
      }
      return
    }
    key = "order " order " by " comm " (" flags ")"
    if (key in asks) {
      asks[key]++
    } else if (length(asks) + length(waits) < kept) {
      asks[key] = 1
    } else {
      past++
    }
  } else if (event == ran) {
    runs["order " order]++
  } else if (event == failed) {
    fails++
  } else {
    unread++
  }
}

# The wakes that waited under a pid, counted with the rest: by the name
# a later line of the spell gave that pid, and else by the pid itself,
# which tells two such wakers apart. The kernel learns a name after the
# wake, so a program's first wake often comes without one and its next
# with it; ten seconds are short for a pid to come round to another
# program. No name reads as a pid, since a name's space is shown by its
# escape.
function settle(    key, part) {
  for (key in waits) {
    split(key, part, SUBSEP)
    asks["order " part[2] " by " (owed[part[1]] == "" ? "pid " part[1] : owed[part[1]]) \
      " (" part[3] ")"] += waits[key]
  }
  delete waits
  delete owed
}

# Each count of a map with its key, as `N for KEY`.
function counted(map,    keys, n, i, out) {
  out = ""
  n = ordered(map, keys, 0, length(map))
  for (i = 1; i <= n; i++) out = out (out == "" ? "" : ", ") map[keys[i]] " for " keys[i]
  return out
}

# What is said after the part before it, with `; ` between the two.
function after(said, more) {
  return said (said == "" ? "" : "; ") more
}

# The spell's line, and nothing where no event came.
function say(    key, keys, n, i, said, total, named) {
  if (length(sizes) + length(runs) + fails + lost + unread == 0) return
  said = ""
  settle()
  if (length(sizes) > 0) {
    total = 0
    named = 0
    said = "woken " counted(sizes)
    for (key in sizes) total += sizes[key]
    said = said "; of them"
    n = ordered(asks, keys, 1, names)
    for (i = 1; i <= n; i++) {
      said = said (i == 1 ? "" : ",") " " asks[keys[i]] " for " keys[i]
      named += asks[keys[i]]
    }
    if (total > named) said = said ", and " (total - named) " more under other names"
    # Said, since whoever fills the names first keeps a later waker out
    # of them, however often it wakes.
    if (past > 0) said = said ", " past " of them past the " kept " counted apart"
  }
  if (length(runs) > 0) said = after(said, "ran " counted(runs))
  # The kernel gives a run that took nothing no size, so these are of any.
  if (fails > 0) said = after(said, fails " runs of any size took nothing")
  if (lost > 0) said = after(said, atleast lost " events lost to a full buffer")
  if (unread > 0) said = after(said, unread " lines unread")
  print "kswapd, for more than a page: " said
  fflush()
  delete sizes
  delete asks
  delete runs
  past = 0
  fails = 0
  lost = 0
  unread = 0
  atleast = ""
}

# The seconds since the machine started, which no setting of the clock
# moves.
function since_start(    up) {
  if ((getline up < "/proc/uptime") <= 0) {
    print "kswapd-wakes can't read /proc/uptime" > "/dev/stderr"
    exit 1
  }
  close("/proc/uptime")
  sub(/ .*/, "", up)
  return up + 0
}

# The clock's second, by the one way the tree's lint of awk leaves to it
# (gawk's own word for the time is refused there): the seed a seeding by
# the time of day leaves, read back by the next. It asks the kernel
# nothing a flood of events would feel.
function clock() {
  srand()
  return srand()
}

BEGIN {
  for (code = 0; code < 256; code++) BYTE[sprintf("%c", code)] = code
  # What stands between a program's name and an event's own part: the
  # pid, the cpu, the flags and the stamp. It can begin at one place
  # alone, since from an earlier one a field would hold a space.
  gap = "[[:space:]]+"
  before = "-[0-9]+" gap "\\[[0-9]+\\]" gap "[^[:space:]]+" gap "[0-9.]+$"
  # How many of a spell's wakers a line names, the most frequent first.
  names = 8
  # How many it counts apart in a spell: a program names itself, and may
  # again at each wake, so past these a wake is counted by its size alone.
  kept = 256
  # How many pids with no name a spell says apart.
  apart = 32
  # Wakes by size, wakes by size, program and flags, and runs by size;
  # then the wakes waiting under a pid for a name, and each such pid's
  # name once a line gave it.
  delete sizes
  delete asks
  delete runs
  delete waits
  delete owed
  past = 0
  fails = 0
  lost = 0
  unread = 0
  # Set where the kernel said it dropped events and not how many.
  atleast = ""
  if (ARGC > 1) {
    while ((getline record < ARGV[1]) > 0) take(record)
    say()
    exit 0
  }
  # A wait for a line ends with the spell, and a line the wait's end falls
  # inside is kept whole for the next.
  events = "/dev/stdin"
  PROCINFO[events, "RETRY"] = 1
  last = since_start()
  now = last
  second = clock()
  got = 0
  while (1) {
    # The time since the start is read after a wait that ended with no
    # line, and else once in a second of the clock's: read for each event
    # it would be most of what a flood of them costs. A spell's end is
    # still told by the time since the start alone.
    if (got <= 0 || clock() != second) {
      second = clock()
      now = since_start()
      if (now - last >= every) {
        say()
        last = now
      }
    }
    left = last + every - now
    PROCINFO[events, "READ_TIMEOUT"] = left > 0.01 ? int(left * 1000) : 10
    got = (getline record < events)
    if (got > 0) {
      take(record)
    } else if (got != -2) {
      # The events ended: what was counted is said, and the holder says
      # why they ended.
      say()
      exit 0
    }
  }
}
