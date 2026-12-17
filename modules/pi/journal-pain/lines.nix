# The lines a program already writes that are pains, for a program that
# writes plain lines and speaks none of the journal's fields, as the
# node does: its owner ruled that the node changes nothing and the
# follower reads its lines as they are said. A row names the program by
# the identifier the journal gives its lines, the file of its source
# that writes the line, the fixed words the line holds, each within one
# line of that source, and what the count is told. checks.nix holds
# every row's words to the file it names, so a line reworded there
# fails here before it is read by nothing. A line is counted only where
# its happening is a pain by itself: a link that failed to dial is not,
# since every move between networks fails some.
[
  {
    # A session the node relayed an end of is found still running.
    program = "mycelium";
    said = ../../../mycelium/src/node/ended/lost.rs;
    holds = [ " runs ten minutes after this node relayed an end of it" ];
    kind = "failed";
    words = "A session ran on after its end was relayed";
  }
  {
    # Lanes are told to the cell that started them as ended by nobody.
    program = "mycelium";
    said = ../../../mycelium/src/node/mod.rs;
    holds = [
      "told "
      " lanes ended with no end asked"
    ];
    kind = "failed";
    words = "Lanes ended with no end asked";
  }
]
