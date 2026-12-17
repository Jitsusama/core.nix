# What of each kind the realm's node keeps the sites' node feed passes to a
# page (home.nix's `feeds.node.kinds`), apart from the feed's socket and its
# acts, since it changes for one reason: the mycelium map coming to read
# another field or kind. Any page here and any process on the machine can
# read a feed, so a field reaches none of them until it is named here.
#
# The map reads, of each forage, only its cell, the purpose its quest
# states, the documents it keeps (each one's kind, title and steps ticked
# and open) and its lineage, for who started it or what it split from: the
# four fields its forage.ts reads, and no other is passed
# (forage-feed-passes-only-what-the-map-reads), so what a quest waits on its
# person for, and the needs a cell serves and relies on, reach no page. It
# reads its cells whole, as `mycelium networks` draws them; of each machine
# only what its foot and its outline say; and the balance service's latest
# reading whole, for each machine's share of the work. Of each tie between
# two cells, when they last talked, how much each said this hour and today,
# and how strong it stood then, never what was said, of what kind or where
# it went. Of each feeding, which receptor fed which cell and when, never
# the change itself or what kind it was. Of each builder the machine sends
# its builds to, the map reads how it stands and what it builds, never its
# host: its `said` is the node's reason, which names the way it's reached (a
# jump host, a proxy) but never an address. The map draws its cells by their
# talk, and a receptor's line to each cell that listens by the `networks`
# each cell's own record lists. Of a network's own record it reads only what
# opens it on one, as the launcher's link asks: its name, its title, its
# cells and the one that leads it, the four fields its network.ts reads
# (network-feed-passes-only-what-the-map-reads), never its machines, its
# builders or its counts. Of a question waiting, only who asked, who owes,
# its intent and since when. No page reads a message, what a question says
# or a hold, and none of those is passed.
{
  forage.fields = [
    "cell"
    "purpose"
    "documents"
    "lineage"
  ];
  cell = { };
  machine.fields = [
    "name"
    "state"
    "model_name"
    "os"
    "system"
    "cpu"
    "memory"
    "disk"
    "disk_free"
    "disk_band"
    "power"
    "room"
    "declared"
    "measured_at"
  ];
  balance = { };
  builder.fields = [
    "name"
    "state"
    "systems"
    "jobs"
    "lent"
    "said"
  ];
  tie.fields = [
    "heard"
    "hour"
    "today"
    "strength"
  ];
  fed.fields = [
    "receptor"
    "cell"
    "at"
  ];
  network.fields = [
    "name"
    "title"
    "cells"
    "lead"
  ];
  # A question one cell put to another that waits on its answer: the map
  # rings its line (modules/mycelium/site/waits.ts). Only its ends, its
  # intent and since when: what the question says is a cell's words to
  # another, and no page is fed them.
  unanswered.fields = [
    "from"
    "waiting_on"
    "since"
    "intent"
  ];
  # Work a cell landed: the map caps each cell that landed some today
  # (modules/mycelium/site/landed.ts). Only when and by whom, never what
  # landed or where, and only the newest 500, which the node lists newest
  # first: more than the busiest day's landings, so none of today's is cut.
  landing = {
    fields = [
      "at"
      "address"
    ];
    limit = 500;
  };
  # The day's talk, which the node folds when it is asked and keeps
  # nothing of after: the map plays its day back by it
  # (modules/mycelium/site/talked.ts), asking once as its scale of the
  # day is first moved. Of each ten minutes, only which pairs talked, how
  # many messages each end sent the other, how strong the pair stood at
  # its end, and who waited on whom for an answer since when: never a
  # word said, a message's id, where it went or of what kind it was.
  talked.fields = [
    "at"
    "pairs"
    "waits"
  ];
}
