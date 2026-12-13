# The checks of disk-account, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  workstation,
  ...
}:
onLinux {
  # Its cases run as it builds, each asked over a socket: a record is the
  # guard's own answer less what names a place, so no path and no
  # folder's name reaches a record or health, with its key, its kind and
  # when it was read, and tells each field the guard's list names; what
  # it serves of an account that says every field, its key, its kind
  # and when it was read among it, is the record the disk's page's
  # tests draw (../disk-guard/site/tests), which says none only as
  # nothing and a budget for each thing the guard holds to one; asks
  # in a burst, or soon after a slow read ended, read the disk once; a kept
  # file that moved, by its time, its size or which file it is, is read
  # at the next look and told to a watch, as a tenth of a GiB on a disk
  # or in swap is, and a look that saw nothing move reads nothing; a disk
  # that says the same keeps its record's time; a disk that won't read
  # has no record, health says why and answers while one is read; a
  # folder within a mount, a mount with a colon in its path, or no
  # socket named, is refused; a watch of another disk's key isn't
  # counted as a watch; and it says
  # `disk-account: ready in N ms` once its socket answers, the program
  # on its error stream, and nothing where it can't listen.
  disk-account-holds-each-disk-as-the-guard-says-it = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in disk-account, its cases included.
  disk-account-passes-clippy = passesClippy "disk-account-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
  # The daemon links the guard as a crate and resolves the guard's
  # dependencies in a lock of its own. An update in one folder and not
  # the other would build the guard's source here against other
  # crates than the guard's own suite ran with, and `serde_json` is
  # among them, which shapes every number the account answers. So each
  # crate the guard's code links in the daemon's lock is held to the
  # guard's lock: there at that version, by checksum, or by source
  # where it's from no registry, and needing nothing it doesn't need
  # there. A lock names no feature, so no crate only the daemon links
  # may ask one of `serde_json`, by its manifest; a feature a fetched
  # crate asks is held only where it brings a crate more. The rule
  # (locks.nix) is held first to small locks, each apart in one way:
  # the tree's two agree, and would pass under any rule.
  disk-account-resolves-the-guards-crates-as-the-guard-does =
    let
      locks = import ./locks.nix { inherit lib; };
      packages = lock: (lib.importTOML lock).package;
      ours = packages ./Cargo.lock;
      guards = packages ../disk-guard/Cargo.lock;
      # The crates of this tree that only the daemon links, each a
      # folder beside this one by its name, whose manifest says what
      # it asks of `serde_json`.
      alone = lib.filter (
        crate: !(crate ? source) && !lib.any (other: other.name == crate.name) guards
      ) ours;
      manifests = lib.genAttrs (map (crate: crate.name) alone) (
        crate: lib.importTOML (../. + "/${crate}/Cargo.toml")
      );
      said = locks.apart ours guards ++ locks.featured manifests;

      # A crate as a lock holds it: fetched, or a folder of the tree.
      fetched = crate: version: checksum: dependencies: {
        name = crate;
        source = "registry";
        inherit version checksum dependencies;
      };
      folder = crate: dependencies: {
        name = crate;
        version = "0.1.0";
        inherit dependencies;
      };
      guard = folder "disk-guard" [ "serde_json" ];
      json = fetched "serde_json" "1.0.154" "aa" [ "itoa" ];
      itoa = fetched "itoa" "1.0.18" "bb" [ ];
      agreed = [
        guard
        json
        itoa
      ];
      lockCases = [
        {
          what = "what only the daemon links, or only the guard's suite, parts no lock";
          ours = agreed ++ [
            (folder "daemon-serve" [ "tokio" ])
            (fetched "tokio" "1.0.0" "cc" [ ])
          ];
          guards = agreed ++ [ (fetched "tokio" "2.0.0" "dd" [ ]) ];
          says = [ ];
        }
        {
          what = "a version moved in one lock is named with the other's";
          ours = [
            guard
            (json // { version = "1.0.150"; })
            itoa
          ];
          says = [ "serde_json@1.0.150 (the guard's serde_json@1.0.154)" ];
        }
        {
          what = "one version at two checksums is named by them";
          ours = [
            guard
            json
            (itoa // { checksum = "ee"; })
          ];
          says = [ "itoa@1.0.18 held at ee (the guard's itoa@1.0.18 held at bb)" ];
        }
        {
          what = "a crate patched to a folder in one lock is named";
          ours = [
            guard
            json
            (folder "itoa" [ ] // { version = "1.0.18"; })
          ];
          says = [ "itoa@1.0.18 held at a folder's path (the guard's itoa@1.0.18 held at bb)" ];
        }
        {
          what = "a crate a feature brings the daemon alone is named";
          ours = [
            guard
            (
              json
              // {
                dependencies = [
                  "itoa"
                  "indexmap"
                ];
              }
            )
            itoa
            (fetched "indexmap" "2.0.0" "ff" [ ])
          ];
          says = [ "indexmap@2.0.0 (the guard's lock holds none)" ];
        }
        {
          what = "a major the guard's lock holds for its suite alone is named as a need";
          ours = [
            (folder "disk-guard" [
              "serde_json"
              "syn"
            ])
            json
            itoa
            (fetched "syn" "3.0.0" "hh" [ ])
          ];
          guards = [
            (folder "disk-guard" [
              "serde_json"
              "syn 2.0.0"
              "test-pace"
            ])
            json
            itoa
            (folder "test-pace" [ "syn 3.0.0" ])
            (fetched "syn" "2.0.0" "gg" [ ])
            (fetched "syn" "3.0.0" "hh" [ ])
          ];
          says = [ "disk-guard@0.1.0 needs syn@3.0.0, which it doesn't in the guard's lock" ];
        }
        {
          what = "a lock that links no serde_json through the guard is no pass";
          ours = [
            (folder "disk-guard" [ ])
            json
            itoa
          ];
          says = [ "disk-guard links no serde_json in the daemon's lock, so nothing was held" ];
        }
      ];
      askCases = [
        {
          what = "a manifest that asks no feature is passed";
          manifest.dependencies = {
            serde_json = "1.0";
            libc.features = [ "extra_traits" ];
          };
          says = [ ];
        }
        {
          what = "a feature asked is named";
          manifest.dependencies.serde_json = {
            version = "1";
            features = [ "preserve_order" ];
          };
          says = [ "one asks serde_json with preserve_order" ];
        }
        {
          what = "a feature asked under another name is named";
          manifest.dependencies.json = {
            package = "serde_json";
            features = [
              "raw_value"
              "std"
            ];
          };
          says = [ "one asks serde_json with raw_value, std" ];
        }
        {
          what = "a feature asked for the cases, or for one target, is named";
          manifest = {
            dev-dependencies.serde_json.features = [ "raw_value" ];
            target."cfg(unix)".dependencies.serde_json.features = [ "std" ];
          };
          says = [
            "one asks serde_json with raw_value"
            "one asks serde_json with std"
          ];
        }
      ];
      untold =
        lib.filter (case: locks.apart case.ours (case.guards or agreed) != case.says) lockCases
        ++ lib.filter (case: locks.featured { one = case.manifest; } != case.says) askCases;
    in
    holds "disk-account-resolves-the-guards-crates-as-the-guard-does" (
      if untold != [ ] then
        "The rule that holds the disk-account daemon's lock to the disk guard's "
        + "(modules/disk-account/locks.nix) no longer tells its own cases: "
        + "${lib.concatMapStringsSep "; " (case: case.what) untold}."
      else
        "The disk guard's code is resolved in the disk-account daemon's lock "
        + "(modules/disk-account/Cargo.lock) as it isn't in the guard's own "
        + "(modules/disk-guard/Cargo.lock): ${lib.concatStringsSep "; " said}. A version "
        + "behind in one folder is moved there with "
        + "`cargo update -p <crate>@<its version> --precise <the other's>`. No update mends "
        + "one version held at two checksums or sources, a need or a crate the guard's lock "
        + "lacks, or a feature: a lock was written by hand, a crate is patched, or a "
        + "manifest asks in the daemon what the guard's doesn't."
    ) (untold == [ ] && said == [ ]);
  # The daemon is started by nothing but an ask at its socket, which is
  # held from login, kept to the account, gone once its unit stops and
  # named to the program, and a switch restarts it as the new one. This
  # holds the units' shape: that the ask starts it and is answered
  # through the socket systemd hands it is systemd's and daemon-serve's,
  # which no check here runs.
  disk-account-starts-only-when-asked =
    let
      home = account workstation;
      service = home.systemd.user.services.disk-account;
      socket = home.systemd.user.sockets.disk-account;
      # A unit's line is kept as a list of one or as the line itself.
      started = lib.concatStringsSep " " (lib.toList service.Service.ExecStart);
    in
    holds "disk-account-starts-only-when-asked"
      "The disk-account daemon starts with the session rather than at the first ask, its socket isn't held from login and kept to the account, or stays once its unit stops, it isn't told that socket, a switch doesn't restart it, or it runs outside the background slice."
      (
        !(service ? Install)
        && socket.Install.WantedBy == [ "sockets.target" ]
        && socket.Socket.ListenStream == "%t/daemons/disk-account.sock"
        && socket.Socket.SocketMode == "0600"
        && (socket.Socket.RemoveOnStop or false)
        && service.Unit.X-SwitchMethod == "restart"
        && service.Unit.Requires == [ "disk-account.socket" ]
        && service.Service.Slice == "background.slice"
        && lib.hasPrefix "@" started
        && lib.hasSuffix "/bin/disk-account disk-account serve --socket ${socket.Socket.ListenStream}" started
      );
}
