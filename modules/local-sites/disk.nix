# The disk's page among the local sites: its mount, its row on the home and
# the feed it reads, each beside the others' in home.nix's options, in a
# file of its own since they change together and for the one page. It
# accounts for every gigabyte on a disk (modules/disk-guard/site), watched
# live from the disk-account daemon (modules/disk-account). All three are
# declared outright, on every machine that imports the local sites, as the
# network page's are: importing is choosing, and the daemon's socket is
# the same on every machine that runs it. A machine runs the daemon by
# importing its module (modules/disk-account/home.nix), as the
# workstation role does for every account of a NixOS machine: systemd then
# holds the socket from login and starts the daemon at the first ask
# there. A machine that imports the sites without that module, which the
# workstation role brings to every account, or one whose socket is gone,
# has the page mounted and listed all the same, and the page says that the
# daemon's socket isn't there; where its socket stands and nothing answers
# there it says so, or, where it has heard the account, keeps what it
# drew and says since when that isn't live.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  sites = import ./site.nix { inherit lib pkgs; };
  # The theme's web kit, which the page reads from the one copy the sites
  # share, as home.nix hands it to every other.
  webKit = config.xdg.dataFile."jitsusama/web".source;
  # The fields of a record the feed passes: those the page reads, written
  # by hand beside those it holds back.
  inherit (import ./disk-fields.nix) fields;
in
{
  config.jitsusama.local-sites = {
    # Every gigabyte on a disk as a ship's hold in section. The water
    # outside the hull says how full the disk is, so the page wears the hue
    # the theme gives what speaks for itself. No option chooses it: it is
    # mounted wherever the sites are. So with the daemon on a machine, the
    # feed below puts the account's figures on the loopback for any process
    # of any account and any page of this origin, as every feed does, while
    # the daemon's socket itself stays the account's alone. A Mac serves no
    # sites, this page among them: their server is a Linux user service
    # and nothing else (home.nix).
    mounts.disk = sites.localSite {
      name = "disk";
      src = ../disk-guard/site;
      inherit webKit;
      tint = "voice";
      # The page's tests, run as it builds, read the same account from the
      # daemon's record trimmed to the fields this machine's feed passes.
      env.DISK_KINDS = builtins.toJSON config.jitsusama.local-sites.feeds.disk.kinds;
    };

    rows.disk = {
      name = "Every gigabyte, stowed";
      what = lib.concatStrings [
        "Where every gigabyte on this machine's disk is, drawn as a ship's hold: how "
        "full it stands against your line, each class by what it holds and what it may "
        "hold, what the drive was written and how worn it is, and what keeps the Nix store."
      ];
      asks = lib.concatStrings [
        "Press a to step through what is over its line; say whether the first screen "
        "tells you how full the disk is and what is over."
      ];
    };

    # The disk-account daemon's account of each disk, a record a disk: what
    # `disk-guard account --json` says (modules/disk-guard/src/accounting.rs)
    # as the daemon tells it, with when its own figures were read. Any page
    # here and any process on the machine can read a feed, and its list of
    # fields is the one gate between them and the daemon that doesn't
    # depend on the daemon. It gates records alone: the daemon's health
    # passes through the feed whole, and there the daemon itself is the
    # only gate, saying a failure as its kind and the kernel's number and
    # never a place. It is a gate at a record's top and no deeper:
    # the server trims a record by the names of its top fields, and passes
    # each field the list names whole, as the daemon told it. So the list
    # is written by hand (disk-fields.nix): the fields the page reads off a
    # record's top and no other, with each field the daemon tells there
    # that the feed holds back named beside them, and why. Today it holds
    # back the record's kind, the swap files' sizes, when the guard last
    # measured what holds the disks and since when it has owed such a
    # measure (`holders_owed_since`), whether a quest has long been
    # unread (`quests_unread_long`), the word of a night's balance that
    # left the disk short (`chunks_short`), what the disk keeps that no
    # file reads (`kept_unread_bytes`), none of which the page draws, and
    # whatever a daemon comes to tell at a record's top that nobody has
    # decided: the answer's `schema`, the `path` asked of, or a field
    # added there tomorrow. Two checks hold the lists, to every field the daemon's
    # record has at its top and to what the page reads off it there
    # (checks.nix), and neither decides anything nested. Inside a field the
    # feed passes, the daemon's own table is still the only gate
    # (modules/disk-account/src/serve/told.rs, which the daemon's suite
    # holds to the guard's list of its answer's fields): a field the daemon
    # comes to tell there is on the feed with no decision made here, and
    # some it tells there today no part of the page reads. The daemon tells
    # no path and no folder's name there: no path but the mount its key
    # names, no class's roots and no folder's or root's own name, the
    # count's notes as how many they are and unread budgets as a yes or no,
    # where the command's answer holds a path in each, and a word that
    # holds a slash as nothing. What it does tell by name is what a machine
    # declares, its classes and its kinds of root, and the kernel's names
    # for its drives. A record's key the feed always passes, whatever the
    # list names, and the key is `disk-account:` then the disk's mount,
    # which the page draws where it says which disk it shows: the one place
    # a record tells, and so a mount under an account's folder would carry
    # that folder's name. The page for its part reads no field that would
    # hold a place, so a daemon that told one inside a field the feed
    # passes would have it on the feed and still not on the page, which
    # its tests hold (modules/disk-guard/site/tests).
    # The socket is the daemon's own word for where it answers, under the
    # account's runtime folder: the value its unit listens on, read from
    # the one file both read rather than written here a second time.
    feeds.disk = {
      socket = import ../disk-account/socket.nix;
      kinds.disk-account = { inherit fields; };
    };
  };
}
