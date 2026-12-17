# The lines a program already writes that are pains, for a program that
# writes plain lines and speaks none of the journal's fields, as the
# node does: its owner ruled that the node changes nothing and the
# follower reads its lines as they are said. A row names what the
# journal itself says of the line's writer, the process's name (`comm`),
# the unit it runs in (`unit`, which also takes a unit named for it
# and a realm, as `mycelium-REALM`) and the slice that unit stands in
# (`slice`), and never the line's identifier: on one laptop the two
# nodes' lines carried `bash` and `starts-its-link`, the scripts their
# units start through. The slice keeps out a unit an agent's command
# starts under the node's name, which lands among the agents' own. The
# three names are held by nothing: a node's unit renamed, moved to
# another slice or started by a program that stays leaves a row reading
# no line with every check green. Then how
# the line opens, where its opening is fixed, the fixed words it holds,
# the file of its source that writes it, and what the count is told,
# under `program`. checks.nix holds each row's opening and words to one
# line of the file it names, so a line reworded there fails here before
# it is read by nothing; no opening or word may hold a brace or a
# backslash, since the source's line is a pattern and the program prints
# what fills it. A line is counted only where its happening is a pain by
# itself: a link that failed to dial is not, since every move between
# networks fails some.
#
# A row marked `counted` is a line its program writes only once it has
# counted the thing to a bar of its own, so the one line is the pain and
# the count is told so: it is sore at that line, where five would never
# come.
#
# Known wrong: a row with no opening trusts every line of its process.
# The node quotes what other machines and workers sent it, so a line of
# its own that quotes such a row's words is counted as that pain. What
# is counted is the row's fixed words and nothing of the quote.
[
  {
    # A session the node relayed an end of is found still running. The
    # line opens with the session's own name, so no opening is fixed.
    program = "mycelium";
    comm = "mycelium";
    unit = "mycelium";
    slice = "agents";
    said = ../../../mycelium/src/node/ended/lost.rs;
    holds = [ " runs ten minutes after this node relayed an end of it" ];
    kind = "failed";
    words = "A session ran on after its end was relayed";
  }
  {
    # Lanes are told to the cell that started them as ended by nobody.
    program = "mycelium";
    comm = "mycelium";
    unit = "mycelium";
    slice = "agents";
    said = ../../../mycelium/src/node/mod.rs;
    opens = "told ";
    holds = [ " lanes ended with no end asked" ];
    kind = "failed";
    words = "Lanes ended with no end asked";
  }
  {
    # A way the node keeps dialling has had no link for five minutes or
    # more: the node says so once a stretch, by a clock that stands
    # still while the machine sleeps. Only the side that dials says it,
    # and the way's name is left out of the words told, so every way is
    # one pain here.
    program = "mycelium";
    comm = "mycelium";
    unit = "mycelium";
    slice = "agents";
    said = ../../../mycelium/src/node/stayed_down.rs;
    opens = "the link over ";
    holds = [ " has stayed down " ];
    kind = "failed";
    words = "A link's way stayed down";
  }
  {
    # A kind of refusal reached the machine's bar for a day: the node
    # counts each and says this once a kind a day. The line opens with
    # the kind's name, which the words told leave out, so every kind is
    # one pain here and the node's log says which.
    program = "mycelium";
    comm = "mycelium";
    unit = "mycelium";
    slice = "agents";
    said = ../../../mycelium/src/unlike.rs;
    holds = [ "was refused 3 times this UTC day on this machine" ];
    kind = "refused";
    words = "A kind of refusal reached its bar for the day";
    counted = true;
  }
]
