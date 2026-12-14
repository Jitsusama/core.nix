# What the disk's feed does with each field of a disk-account record, by
# the field's name at the record's top, which is all a feed declares: it
# passes the field to its readers, or holds it back. disk.nix declares
# `fields` on the feed. Both lists are written by hand, on purpose: any
# page here and any process on the machine can read a feed, so a field
# the daemon comes to tell at a record's top reaches none of them until
# someone decides it here. Two checks keep the lists from drifting
# (checks.nix): disk-feed-decides-each-field-the-daemon-tells holds every
# field at the top of the daemon's record to exactly one of them, and
# disk-feed-passes-what-its-page-reads-and-no-more holds `fields` to what
# the page reads off a record's top. Nothing here decides what is inside
# a field: one that is passed is passed whole, so a field the daemon
# comes to tell inside it reaches every reader undecided, and there the
# daemon's own table (modules/disk-account/src/serve/told.rs, held to the
# guard's list) is still the only gate. The daemon tells no path and no
# folder's name there. The lists gate records alone: the daemon's health
# passes through the feed whole, and there the daemon itself is the only
# gate, saying a failure as its kind and the kernel's number and never a
# place. A record's key is in neither list: every feed passes it,
# whatever it declares.
{
  # Each field the disk's page reads off a record's top
  # (modules/disk-guard/site/model.ts and kept.ts), and no other. Each is
  # passed whole, with whatever the daemon tells inside it.
  fields = [
    "size_bytes"
    "free_bytes"
    "used_bytes"
    "lines"
    "btrfs"
    "divided_bytes"
    "classes"
    "counted_at"
    "read_at"
    "count_notes"
    "shared_between_classes_bytes"
    "uncounted_bytes"
    "swap_peaks"
    "written"
    "store"
    "budgets"
    "budgets_unread"
  ];

  # Each field the daemon tells that the feed keeps from its readers.
  heldBack = [
    # The record's kind: a page watches by kind, and reads it from no
    # record.
    "kind"
    # Each swap file's size and what of it is in use: the page draws
    # nothing from it.
    "swap_files"
    # When the account's guard last began a whole measure of what holds
    # the disks: it dates the guard's own status, which no part of this
    # page draws.
    "holders_measured_at"
    # Since when that guard has owed such a measure: the same status's,
    # and nothing this page draws either.
    "holders_owed_since"
    # Whether a quest's README has been unread for more than a day,
    # which stops the account's guard clearing a tree's builds: the
    # page draws nothing from it yet.
    "quests_unread_long"
    # The word of a night's balance that ended with the disk short of
    # room in no chunk, where writes fail as full with room showing
    # free: the page draws nothing from it yet.
    "chunks_short"
    # What the disk keeps that nothing reads, of runs held whole for the
    # parts of them still read: the page draws nothing from it yet.
    # Each class's and each folder's goes out all the same, inside
    # `classes`, which is passed whole with whatever the daemon tells
    # there.
    "kept_unread_bytes"
  ];
}
