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
# there. Where none runs, as on a Mac, whose guard counts no classes, the
# page is mounted and listed all the same and says that no disk-account
# daemon runs on this machine; where one runs and doesn't answer it says
# so, or, where it has heard the account, keeps what it drew and says
# since when that isn't live.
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
    # the theme gives what speaks for itself.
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
    # depend on the daemon. So the list is written by hand
    # (disk-fields.nix): the fields the page reads and no other, with each
    # field the daemon tells that the feed holds back named beside them, and
    # why. Today it holds back the swap files' sizes and when the guard
    # last measured what holds the disks, neither of which the page draws,
    # and whatever a daemon comes to tell that nobody has decided: the
    # answer's `schema`, the `path` asked of, or a field added tomorrow.
    # Two checks hold the lists, to every field the daemon's record has and
    # to what the page reads (checks.nix). What the list names is whole
    # fields: each is passed as the daemon told it, whatever is inside, so
    # the feed keeps nothing out of a field it passes. A record's key the
    # feed always passes, whatever the list names, and the key is
    # `disk-account:` then the disk's mount, which the page draws where it
    # says which disk it shows: the one place a record tells, and so a
    # mount under an account's folder would carry that folder's name.
    # Keeping places out of the rest is the daemon's to do, by its table
    # and the cases that hold it (modules/disk-account/src/serve/told.rs):
    # it tells no path but the mount its key names, no class's roots and no
    # folder's or root's own name, the count's notes as how many they are
    # and unread budgets as a yes or no, where the command's answer holds a
    # path in each, and a word that holds a slash as nothing. What it does
    # tell by name is what a machine declares, its classes and its kinds of
    # root, and the kernel's names for its drives. The page for its part
    # reads no field that would hold a place, so a daemon that told one
    # inside a field the feed passes would have it on the feed and still
    # not on the page, which its tests hold (modules/disk-guard/site/tests).
    # The socket is the daemon's own word for where it answers, under the
    # account's runtime folder: the value its unit listens on, read from
    # the one file both read rather than written here a second time.
    feeds.disk = {
      socket = import ../disk-account/socket.nix;
      kinds.disk-account = { inherit fields; };
    };
  };
}
