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
# networks fails some. A way that has stayed down while another link of
# the node's stood is: the node says it once a stretch, and never of a
# machine with no network at all. A row whose source keeps the line's
# fixed parts apart, in an array under a name, gives that name as
# `under`: the array is then held whole to the row's opening and words,
# in their order, and the row gives as `written` what the source says
# where it builds the line from them, each held to a line of it. A row
# may give `lacks`, words its line never holds: another line of the
# program's that opens the same and goes on in words it was sent can
# quote every word the row looks for, and is told apart by those.
#
# A program that colours what it writes, as the shell of windows does,
# has its every line kept by the journal as bytes, and its logger opens
# each with words of its own that no source of the program says. Such a
# line is read with its colours taken out, and a row of such a program
# gives those words as `logged`: the line opens with them and then as
# the row's opening says, so a line of the program's that only quotes
# the row's words, as the shell quotes what a session said, is not the
# row's. What a logger writes is held by nothing, as a row's process,
# unit and slice are not: reworded, the row reads no line with every
# check green. Every opening and word of every row is plain letters,
# held by checks.nix: one that is not would never be heard in a line
# kept as bytes.
#
# A row marked `counted` is a line its program writes only once it has
# counted the thing to a bar of its own, so the one line is the pain and
# the count is told so: it is sore at that line, where five would never
# come. Such a row must say how its line opens, since one line that
# only quoted its words would be sore too. A row marked `named` is a
# line that says, right after its opening, one word naming what it is
# about, which the source fills in: that word is told before the row's
# words, so each thing named is a pain of its own. Such a line is held
# whole: after the name come the words the source keeps under the name
# the row gives as `under`, which open as the row's one `holds` says
# and close as its `ends` says, with nothing after. The node says many
# lines that open as its own and go on in another's words, a file's
# name among them, and none of those ends so.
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
    # A kind of refusal reached the machine's bar for a day: the node
    # counts each and says this once a kind a day, naming the kind
    # first, so each kind is a pain of its own. A line another machine
    # said comes into this node's log behind where it came from, and
    # so opens otherwise.
    program = "mycelium";
    comm = "mycelium";
    unit = "mycelium";
    slice = "agents";
    said = ../../../mycelium/src/unlike.rs;
    opens = "mycelium: ";
    named = true;
    under = "AT_ITS_BAR";
    holds = [ "was refused 3 times this UTC day on this machine" ];
    ends = "refusal counts as a pain of the machine";
    kind = "refused";
    words = "was refused at its bar";
    counted = true;
  }
  {
    # A way stayed down five minutes while another link of the node's
    # stood, said once a stretch for each way: once for as long as it
    # stays down, and again only after its link stood or the node had
    # no link at all. It is met, not counted, so five in a day are
    # sore: a batch of links down together, or one way that keeps
    # falling. The dial that failed opens the same and ends in the far
    # end's words, so a line that holds its « failed: » is not this.
    #
    # Known wrong: one link that goes down and stays down says one line
    # and is never sore, so it is told to nobody. It is not counted at
    # its one line because every way is one pain here, which a first
    # line would quiet for a week on a machine that dials fifty.
    program = "mycelium";
    comm = "mycelium";
    unit = "mycelium";
    slice = "agents";
    said = ../../../mycelium/src/node/stayed_down.rs;
    opens = "the link over ";
    under = "FIXED";
    holds = [
      " has stayed down "
      " while another link of this node's stood"
    ];
    written = [
      "let [over, down_for, while_another] = FIXED;"
      "\"{over}{described}{down_for}{} minutes{while_another}: "
    ];
    lacks = [ " failed: " ];
    kind = "failed";
    words = "A link stayed down while another stood";
  }
  {
    # An ask the agents daemon serves stood on no row of the person's
    # list for ninety seconds, said by the shell once an ask, with the
    # ask's session and kind after the words. Before this the standing
    # watch alone found a row left off the list. It is met, not
    # counted, so five in a day are sore.
    #
    # Known wrong: the daemon may still serve an ask its session let go,
    # and the shell then says this line of the daemon's lag. It is said
    # once an ask by each shell, so one ask left off through five starts
    # of the shell in a day is sore by itself. A line's end inside words
    # the shell quotes would begin a line of the quoted words' own.
    program = "ask-life";
    comm = ".quickshell-wra";
    unit = "quickshell";
    slice = "session";
    said = ../../quickshell/launcher/AskLife.js;
    logged = "  INFO qml: ";
    opens = "Now: an ask the agents daemon serves ";
    holds = [ "stood on no row of his list, of " ];
    kind = "failed";
    words = "An ask the agents daemon served stood on no row of the person's list";
  }
  {
    # A bell that was held, as while a call was on, rang at a later
    # raising of its ask, said by the shell once for each such raising
    # with nothing after the words. Before this the standing watch
    # alone heard a bell ring late. It is met, not counted, so five in
    # a day are sore.
    program = "bell";
    comm = ".quickshell-wra";
    unit = "quickshell";
    slice = "session";
    said = ../../quickshell/WantMoves.js;
    logged = "  INFO qml: ";
    opens = "sessions: own pain: ";
    holds = [ "A held bell rang at a later raising" ];
    kind = "failed";
    words = "A held bell rang at a later raising";
  }
  {
    # An ask whose sum had gone by the bell rang again because its
    # session raised it under another want, said by the shell once for
    # each such raising. It is a pain of its own beside the held bell,
    # since its cause is a session's restart and not a hold.
    program = "bell";
    comm = ".quickshell-wra";
    unit = "quickshell";
    slice = "session";
    said = ../../quickshell/WantMoves.js;
    logged = "  INFO qml: ";
    opens = "sessions: own pain: ";
    holds = [ "An ask the person had heard rang again under another want" ];
    kind = "failed";
    words = "An ask the person had heard rang again under another want";
  }
]
