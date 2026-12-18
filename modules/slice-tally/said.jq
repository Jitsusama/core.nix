# From nft's listing of the slice tally's table, read with the control groups hidden so
# each element is named by its group's number: first, on one line, the counts of every
# group that still stands, by its path, as counters.json holds them; then, a line each,
# the nft command that takes out an element of a group that has ended.
# $live is what a walk said of each group four and five deep, a line each, the group's
# number (its folder's inode) and its path with a slash after it. $at is the second the
# listing was made. $table is the table as nft is told it, its family first. $last is
# what the last read said, the file whole in a list, or an empty list.
#
# An element's age is what has gone of its set's timeout, which the kernel counts by a
# clock that stops while the machine sleeps and nft says in rounded seconds. So since
# when a group's counts run is worked out once, at the first read that finds the group,
# and kept from the last file after: by its number, so a group begun again under an old
# path is new, and only while no count of it fell, so a table made afresh under it,
# which starts every count again, is said from its new first packet. Where the new
# counts pass the old within one read the old since stands, over counts that hold
# less than were sent since it.
def kinds: ["received", "sent", "received_here", "sent_here"];

($last[0].groups // {}) as $was
| (
    $live | split("\n")
    | map(select(length > 0) | capture("^(?<id>[0-9]+) (?<path>.+)/$"))
    | map({key: .id, value: .path}) | from_entries
  ) as $paths
| [
    .nftables[] | .set? | select(. != null) | . as $set
    | ($set.name | capture("^(?<kind>[a-z_]+)[45]$")) as $named
    | ($set.elem // [])[] | .elem
    # nft names a group it finds no path for by its number, in digits. Only digits go
    # into a command for nft, and only a counted element is said.
    | (.val | tostring) as $id
    | if ($id | test("^[0-9]+$")) then . else
        error("an element of \($set.name) is named \($id | tojson), which is no number")
      end
    | {
        set: $set.name, kind: $named.kind, id: $id,
        bytes: (.counter.bytes // error("an element of \($set.name) holds no counter")),
        since: ($at - ($set.timeout - .expires))
      }
  ] as $counted
| (
    $counted | map(select($paths[.id] != null)) | group_by(.id)
    | map(
        .[0].id as $id
        | $paths[$id] as $path
        | $was[$path] as $then
        | (map({key: .kind, value: .bytes}) | from_entries) as $bytes
        | (kinds | map({key: ., value: ($bytes[.] // 0)}) | from_entries) as $now
        | (
            $then != null and $then.id == $id
            and (kinds | all(. as $kind | $now[$kind] >= $then[$kind]))
          ) as $goes_on
        | {
            key: $path,
            value: (
              {id: $id, since: (if $goes_on then $then.since else map(.since) | min end)}
              + $now
            )
          }
      )
    | from_entries | {at: $at, groups: .} | tojson
  ),
  ($counted[] | select($paths[.id] == null) | "delete element \($table) \(.set) { \(.id) }")
