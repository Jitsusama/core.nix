# The checks of cargo, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  holds,
  lib,
  onLinux,
  pkgs,
  workstation,
  ...
}:
onLinux {
  # cargo builds a program with the config an account gets, and mold is the
  # linker that wrote it, through the linker setting rather than rustflags, which
  # would keep a crate build cache from serving any crate. mold still writes it
  # when rustflags ask for another linker, as rustc's own -fuse-ld does.
  cargo-links-with-mold =
    let
      home = account workstation;
      files = home.home.file;
      # rustflags the account's environment sets, from its shells or its user
      # manager, which a cache reads as the config file's.
      flagged = builtins.filter (pkgs.lib.hasInfix "RUSTFLAGS") (
        builtins.attrNames (home.home.sessionVariables // home.systemd.user.sessionVariables)
      );
    in
    pkgs.runCommandCC "cargo-links-with-mold"
      {
        nativeBuildInputs = [
          pkgs.cargo
          pkgs.rustc
        ];
      }
      ''
        export HOME=$PWD CARGO_HOME=$PWD/.cargo
        # The account's build folder is on the machine's filesystem for
        # builds, which the sandbox hasn't got.
        export CARGO_BUILD_BUILD_DIR=$PWD/build
        mkdir -p .cargo hello/src
        cp ${files.".cargo/config.toml".source} .cargo/config.toml
        printf '[package]\nname = "hello"\nversion = "0.1.0"\nedition = "2024"\n' > hello/Cargo.toml
        echo 'fn main() {}' > hello/src/main.rs
        cargo build --offline --quiet --manifest-path hello/Cargo.toml
        readelf -p .comment hello/target/debug/hello | grep mold
        RUSTFLAGS='-C link-arg=-fuse-ld=bfd' cargo build --offline --quiet --manifest-path hello/Cargo.toml
        readelf -p .comment hello/target/debug/hello | grep mold
        if grep -q rustflags .cargo/config.toml; then
          echo 'the account config sets rustflags, which turn a crate build cache off' >&2
          exit 1
        fi
        for name in ${pkgs.lib.escapeShellArgs flagged}; do
          echo "the account's environment sets $name, which turns a crate build cache off" >&2
          exit 1
        done
        touch $out
      '';

  # A workstation's cargo keeps each workspace's intermediates on the
  # filesystem builds have to themselves, and the disk guard collects them
  # there as it does a target.
  cargo-builds-on-their-own-filesystem =
    let
      home = account workstation;
      folder = workstation.config.jitsusama.cargo.builds.folder;
      guarded = home.jitsusama.disk-guard.settings.sources.cargo-builds or null;
    in
    holds "cargo-builds-on-their-own-filesystem"
      "A workstation account's cargo builds outside the builds' own filesystem, the disk guard doesn't collect there, or nothing mounts it."
      (
        home.programs.cargo.settings.build.build-dir == "${folder}/someone/{workspace-path-hash}"
        && guarded.roots or [ ] == [ "${folder}/someone" ]
        && guarded.depth or null == 2
        && workstation.config.systemd.services ? cargo-builds
      );

  # A machine that stays up has no start to copy its image afresh at, so
  # each night the program is asked to let go of the mounted one, by
  # night only, over the image, size, folder and accounts the unit
  # attaches, with no catching up, since a night missed is a start, which
  # copies it. A run is left alone by a switch, and started again where it
  # fails, since the program then mounts the folder it left unmounted,
  # though not for a lock it waited out, nor where a signal ended it,
  # since it has then mounted the folder itself and a run ended at its
  # half hour would otherwise start again all night; under no condition
  # or assertion of any name that would skip that mending. That systemd
  # reads those settings so is its own to hold, and is run by no check.
  cargos-image-lets-go-each-night =
    let
      units = workstation.config.systemd;
      nightly = units.services.cargo-builds-let-go;
      timer = units.timers.cargo-builds-let-go;
      attach = units.services.cargo-builds.serviceConfig.ExecStart;
      asked = builtins.replaceStrings [ " attach " ] [ " let-go --by-night " ] attach;
    in
    holds "cargos-image-lets-go-each-night"
      "A workstation doesn't ask cargo's mounted image to let go each night at 04:15 and by night only, asks it of another image or folder than it attaches, catches up a night missed, lets a switch end a run, doesn't end a run at half an hour, starts again one a signal ended, or doesn't start again, half a minute on and four times in half an hour at most and under no condition, a run that failed with the folder unmounted."
      (
        timer.timerConfig.OnCalendar == "*-*-* 04:15"
        && !(timer.timerConfig.Persistent or false)
        && timer.wantedBy == [ "timers.target" ]
        && nightly.serviceConfig.ExecStart == asked
        && !nightly.restartIfChanged
        && nightly.serviceConfig.TimeoutStartSec == "30min"
        && nightly.serviceConfig.Restart == "on-failure"
        && nightly.serviceConfig.RestartSec == "30s"
        && nightly.serviceConfig.RestartPreventExitStatus == "75 129 130 143"
        && nightly.unitConfig.StartLimitBurst == 4
        && nightly.unitConfig.StartLimitIntervalSec == "30min"
        && !(lib.any (name: lib.hasPrefix "Condition" name || lib.hasPrefix "Assert" name) (
          lib.attrNames nightly.unitConfig
        ))
        && !(nightly.serviceConfig ? ExecCondition)
      );
}
