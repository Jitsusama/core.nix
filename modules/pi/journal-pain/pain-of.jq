# From one line of the journal, as its follower gives it, the line heard.sh
# reads: its cursor, the hour it was written in and the pain it is, as its
# kind, its program and its words, a tab between and `=` before each, so an
# empty one still stands in its place. $table is the table heard.sh was
# given, slurped: the slices the sessions run in and the rows of lines.nix.
#
# A line that carries the field is the pain it says, or of kind `session`
# where it was written from one of the sessions' slices and `unplaced`
# where the journal says no place for it. Any other is the first row of
# the table whose process and unit the journal says wrote it, and whose
# opening and every word its MESSAGE holds, or of kind `none`. A field that
# is no text, as one journald gave as bytes, reads as empty, and a tab, a
# line's end or a backslash in one as a space. A line written over an hour
# before it is read has `stale` for its hour, and one with no time `0`.
def text: if type == "string" then gsub("[\\t\\n\\r\\\\]"; " ") else "" end;
# Whether a unit's or a slice's name is $base's own or one named for it.
def named($base; $kind):
  . == $base + $kind or (startswith($base + "-") and endswith($kind));
(.SYSLOG_IDENTIFIER | text) as $program
| (._COMM | text) as $comm
| (._SYSTEMD_USER_UNIT | text) as $unit
| (._SYSTEMD_CGROUP | text | split("/")) as $placed
| (.MESSAGE | text) as $said
| (((.__REALTIME_TIMESTAMP | tonumber?) // 0) / 1000000) as $at
| (if (.OWN_PAIN | type) == "string" then
    if $placed == [] then
      ["unplaced", $program, ""]
    elif any($table[0].sessions[]; . as $base | any($placed[]; named($base; ".slice"))) then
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
          and ((.opens // "") as $opens | $said | startswith($opens))
          and all(.holds[]; . as $held | $said | contains($held))
        )
    ) // null)
    | if . == null then ["none", "", ""] else [.kind, .program, .words] end
  end) as $pain
| (if $at > 0 and now - $at > 3600 then "stale" else ($at / 3600 | floor | tostring) end)
  as $hour
| [(.__CURSOR | text), $hour] + $pain
| map("=" + .)
| @tsv
