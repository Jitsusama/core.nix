# What the disk's feed does with each field of a disk-account record, by
# the field's name at the record's top, which is all a feed declares: it
# passes the field to its readers, or holds it back. disk.nix declares
# `fields` on the feed. Both lists are written by hand, on purpose: any
# page here and any process on the machine can read a feed, so a field
# the daemon comes to tell reaches none of them until someone decides it
# here. Two checks keep the lists from drifting (checks.nix):
# disk-feed-decides-each-field-the-daemon-tells holds every field of the
# daemon's record to exactly one of them, and
# disk-feed-passes-what-its-page-reads-and-no-more holds `fields` to what
# the page reads. A record's key is in neither: every feed passes it,
# whatever it declares.
{
  # Each field the disk's page reads off a record
  # (modules/disk-guard/site/model.ts and kept.ts), and no other.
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
  ];
}
