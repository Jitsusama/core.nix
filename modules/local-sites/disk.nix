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
      no such daemon, the page is neither mounted nor listed.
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

    # The disk-account daemon's account of each disk, a record a disk, as
    # `disk-guard account --json` says it (modules/disk-guard/src/accounting.rs)
    # with when its own figures were read. Any page here and any process
    # on the machine can read a feed, so the daemon tells no path and no
    # name of a folder, a root or a drive inside these, and the two fields
    # that are nothing else, the path asked of and the swap files by path,
    # are left undeclared: the page reads sizes, the classes' own names as
    # their machine declared them, what each is for, and when.
    feeds.disk = {
      socket = cfg.diskAccount;
      kinds.disk-account.fields = [
        "schema"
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
    };
  };
}
