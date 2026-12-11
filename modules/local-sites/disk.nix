# The disk's page among the local sites: its mount, its row on the home and
# the feed it reads, each beside the others' in home.nix's options, in a
# file of its own since they change together and for the one page. It
# accounts for every gigabyte on a disk (modules/disk-guard/site), watched
# live from the disk-account daemon, so all three sit behind the one thing
# that daemon gives a machine: the socket it answers on. A machine that
# runs none sets nothing, and neither mounts nor lists the page.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.local-sites;
  sites = import ./site.nix { inherit lib pkgs; };
  # The theme's web kit, which the page reads from the one copy the sites
  # share, as home.nix hands it to every other.
  webKit = config.xdg.dataFile."jitsusama/web".source;
  # The fields of a record the feed passes: those the page reads, written
  # by hand beside those it holds back.
  inherit (import ./disk-fields.nix) fields;
in
{
  options.jitsusama.local-sites.diskAccount = lib.mkOption {
    type = lib.types.nullOr lib.types.str;
    default = null;
    example = "daemons/disk-account.sock";
    description = ''
      The disk-account daemon's socket on a machine that runs it, absolute
      or under the user's runtime folder: the disk's page is then mounted
      at disk/ and reads its feed from there. Left null, on a machine with
      no such daemon, the page is neither mounted nor listed. A machine
      runs the daemon by importing its module
      (modules/disk-account/home.nix), as the workstation role does for
      every account of a NixOS machine: systemd then holds
      daemons/disk-account.sock in the account's runtime folder from login
      and starts the daemon at the first ask there. So the machine that
      names that socket here is one that imports the module, and on any
      other nothing answers. While the daemon doesn't answer, the page
      says it isn't hearing the disk's account, or, where it has heard
      it, keeps what it drew and says since when that isn't live.
      Whatever does answer here is drawn as the disk's account, so name
      only that daemon's socket.
    '';
  };

  config.jitsusama.local-sites = lib.mkIf (cfg.diskAccount != null) {
    # Every gigabyte on a disk as a ship's hold in section. The water
    # outside the hull says how full the disk is, so the page wears the hue
    # the theme gives what speaks for itself.
    mounts.disk = sites.localSite {
      name = "disk";
      src = ../disk-guard/site;
      inherit webKit;
      tint = "voice";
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
    feeds.disk = {
      socket = cfg.diskAccount;
      kinds.disk-account = { inherit fields; };
    };
  };
}
