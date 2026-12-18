# From one line of the journal, as its follower gives it, the line heard.sh
# reads: its cursor, the hour it was written in and the pain it is, as its
# kind, its program and its words, then who wrote it, the words as the
# count would know them and how the count is told, `met` or, for a row
# whose program counted it to a bar of its own, `counted`; a tab between
# and `=` before each, so an empty one still stands in its place. $table
# is the table heard.sh was given, slurped: the units the machine runs
# its agents in, the part of those that is the person's own, and the
# rows of lines.nix.
#
# A line that carries the field is the pain it says, or of kind `session`
# where it was written from one of the agents' units and `unplaced` where
# the journal says no place for it. Any other is the first row of the
# table whose process the journal says wrote it, in the row's unit and
# that unit's own place in the row's slice, and whose opening and every
# word its MESSAGE holds and none of the words the row says it lacks,
# or of kind `none`. A row that says its line
# names what it is about takes the one word after its opening, where it
# is a name's letters, the row's words follow it and the line ends as the
# row says, and tells it before its own words. A plain line is asked its
# place as well as its unit, since a unit an agent's command starts under
# the node's name lands among the agents' and not where the node runs. A
# field that is no text, as one journald gave as bytes, reads as empty,
# and a tab, a line's end or a backslash in one as a space. A MESSAGE
# alone is read where it came as bytes, for a row's words: journald keeps
# a line so where it holds a byte no text may, and a program that colours
# what it writes, as a shell of windows does, writes every line so. Each
# colour is taken out whole, as the escape that begins it, a bracket,
# its numbers and the letter that ends it, and every other byte that is
# no plain letter reads as a space, so two words such a byte stood
# between are never read as one. What is left opens as the program's
# logger opens every line, which a row of such a program says as
# `logged`, before its own opening. Known wrong: a row's word that is
# not plain letters is never heard in a line kept as bytes. A line written
# over an hour before it is read has `stale` for its hour, and one with no
# time `0`.
#
# Who wrote it is what the journal says, never what the line says of
# itself: the unit where that is a service, the process otherwise. The
# words as the count would know them are the first six with every number
# made alike, so one pain said with a number that moves is one pain here
# too.
def text: if type == "string" then gsub("[\\t\\n\\r\\\\]"; " ") else "" end;
# What a line said, where journald gave it as text or as its bytes.
def said:
  if type == "array" and all(.[]; type == "number") then
    [.[] | if (. >= 32 and . < 127) or . == 27 then . else 32 end]
    | implode
    | gsub("\u001b\\[[0-9;]*[A-Za-z]"; "")
    | gsub("\u001b"; " ")
    | text
  else
    text
  end;
# Whether a unit's name is $base's own or one named for it.
def named($base; $kind):
  . == $base + $kind or (startswith($base + "-") and endswith($kind));
# Whether a place holds one of $parts below the account's manager.
def among($parts): . as $place | any($parts[]; . as $part | $place | contains("/" + $part));
(.SYSLOG_IDENTIFIER | text) as $program
| (._COMM | text) as $comm
| (._SYSTEMD_USER_UNIT | text) as $unit
| (._SYSTEMD_CGROUP | text) as $placed
| (.MESSAGE | said) as $said
| (((.__REALTIME_TIMESTAMP | tonumber?) // 0) / 1000000) as $at
| (if $unit | endswith(".service") then $unit elif $comm != "" then $comm else $program end)
  as $writer
| (if (.OWN_PAIN | type) == "string" then
    if $placed == "" then
      ["unplaced", $program, ""]
    elif ($placed + "/" | among($table[0].agents))
      and ($placed + "/" | among($table[0].persons) | not)
    then
      ["session", $program, ""]
    else
      [.OWN_PAIN, $program, (.OWN_PAIN_WORDS | text)]
    end
  else
    (first(
      $table[0].lines[]
      | select(
          .comm == $comm
          and (.unit as $base | $unit | named($base; ".service"))
          and (.slice as $slice | $placed | endswith("/" + $slice + ".slice/" + $unit))
          and (((.logged // "") + (.opens // "")) as $opens | $said | startswith($opens))
          and all(.holds[]; . as $held | $said | contains($held))
          and all((.lacks // [])[]; . as $lacked | $said | contains($lacked) | not)
        )
      | if .named == true then
          ((.logged // "") + (.opens // "")) as $opens
          | .holds[0] as $next
          | ($said | ltrimstr($opens) | split(" ")[0] // "") as $name
          | select(
              ($name | test("^[a-z0-9:._-]{1,64}$"))
              and ($said | startswith($opens + $name + " " + $next))
              and ((.ends // "") as $ends | $ends != "" and ($said | endswith($ends)))
            )
          | .words = $name + " " + .words
        else
          .
        end
    ) // null)
    | if . == null then ["none", "", ""]
      else [.kind, .program, .words, (if .counted == true then "counted" else "met" end)]
      end
  end) as $pain
| (if $at > 0 and now - $at > 3600 then "stale" else ($at / 3600 | floor | tostring) end)
  as $hour
| ($pain[2] | gsub("[0-9]+"; "N") | split(" ") | map(select(. != "")) | .[0:6] | join(" "))
  as $alike
| [(.__CURSOR | text), $hour] + $pain[0:3] + [$writer, $alike, ($pain[3] // "met")]
| map("=" + .)
| @tsv
