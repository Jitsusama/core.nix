# The checks of nix-daemon, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  bareDarwin,
  bareNixos,
  holds,
  lib,
  macWorkstation,
  onLinux,
  passesClippy,
  pkgs,
  self,
  workstation,
  ...
}:
{
  # A Mac's daemon signs only if the line naming its key is written for its
  # Nix to include, and the key is made before /etc is, under the name it
  # was given or, with none, the Mac's own. Nothing else would say a Mac
  # signed nothing until another machine refused what it built.
  a-mac-signs-what-it-builds =
    let
      inherit (macWorkstation) config;
      made = config.system.activationScripts.preActivation.text;
      named =
        (bareDarwin [
          self.darwinModules.nix-daemon
          { jitsusama.nix-daemon.keyName = "mac-1"; }
        ]).config.system.activationScripts.preActivation.text;
    in
    holds "a-mac-signs-what-it-builds"
      "A Mac's Nix isn't told to sign with /etc/nix/signing-key, or the key isn't made under its name."
      (
        config.environment.etc."nix/signing.conf".text == ''
          secret-key-files = /etc/nix/signing-key
          post-build-hook = /etc/nix/sign-what-came-back
        ''
        && config.environment.etc ? "nix/sign-what-came-back"
        && lib.hasInfix "-signing-key.sh " made
        && lib.hasInfix "scutil --get LocalHostName)-1" made
        && lib.hasInfix " mac-1 /etc/nix/signing-key /etc/nix/signing-key.pub" named
      );

  # The door hands each connection a daemon of its own, and systemd refuses
  # the 65th at once unless the socket says how many it takes. On 4 December
  # a machine running four gates beside a round of VM tests held 46 to 55
  # connections at a door left at that default; one was refused, and a
  # gate's evaluation ended "cannot open connection to remote store ...
  # Broken pipe" nine minutes in, with no check of the change's run. So
  # the floor is twice the 64 that refused a caller, the least headroom
  # taken. The bound is held from above as well: it is all that counts
  # the daemons a sandbox starts outside itself, in the account's own
  # slice. As gates use them each holds some 18 MB and 18 tasks, so 1024
  # hold 18 GB at rest, and nothing bounds what one holds for a caller
  # that means it to hold more.
  the-sandboxes-door-takes-enough-callers-and-no-more =
    let
      door = workstation.config.systemd.user.sockets.nix-untrusted.socketConfig;
      most = door.MaxConnections or 64;
    in
    holds "the-sandboxes-door-takes-enough-callers-and-no-more"
      "The Nix daemon's door for sandboxes takes ${toString most} connections at once: fewer than 128 is under twice the 64 that refused a gate on 4 December, and more than 256 lets a sandbox start more daemons outside itself than the 4.5 GB that many hold at rest."
      (most >= 128 && most <= 256);

  # Nix's builds yield to the person's programs only if their slice sits beside
  # user.slice, at a lower weight. A dash in its name nests it in a parent at
  # the default weight, and nothing says so.
  nix-builds-yield-to-the-person =
    let
      inherit (workstation.config) systemd;
      slice = systemd.services.nix-daemon.serviceConfig.Slice;
      name = lib.removeSuffix ".slice" slice;
    in
    holds "nix-builds-yield-to-the-person"
      "The Nix daemon's slice, ${slice}, isn't beside user.slice at a lower weight."
      (
        !(lib.hasInfix "-" name)
        &&
          (systemd.slices.${name}.sliceConfig.CPUWeight or 100)
          < (systemd.slices.user.sliceConfig.CPUWeight or 100)
      );

  # A builder over ssh-ng that trusts a machine's root keeps the sandbox
  # setting its daemon sends. Exactly true, never "relaxed", where a
  # derivation may ask its way out, and no fallback, which would build bare
  # without one. extraOptions and the daemon's NIX_CONFIG come after the
  # settings and win, so neither may name the sandbox.
  nix-builds-only-in-its-sandbox =
    let
      inherit (workstation.config) nix systemd;
      inherit (nix.settings) sandbox sandbox-fallback;
      later = nix.extraOptions + (systemd.services.nix-daemon.environment.NIX_CONFIG or "");
    in
    holds "nix-builds-only-in-its-sandbox"
      (
        "The Nix daemon builds outside its sandbox: sandbox is ${builtins.toJSON sandbox}, "
        + "sandbox-fallback ${builtins.toJSON sandbox-fallback}, or a later line names it."
      )
      (
        builtins.isBool sandbox
        && sandbox
        && builtins.isBool sandbox-fallback
        && !sandbox-fallback
        && !lib.hasInfix "sandbox" later
      );

  # Nix collects garbage during a build once free space falls under min-free,
  # and stops at max-free. A max-free at or under min-free stops it before it
  # starts, and nothing says so. It's the last resort beneath the disk guard,
  # so it starts only past the guard's urgent band, a tenth free
  # (modules/disk-guard/src/config.rs), on a disk as small as 120 GB: above
  # it, every add to a store the guard had cleared began a collection that
  # couldn't free what it wanted, holding the store's lock inside the add.
  nix-collects-before-the-disk-fills =
    let
      inherit (workstation.config.nix.settings) min-free max-free;
      urgent = 120 * 1000 * 1000 * 1000 / 10;
    in
    holds "nix-collects-before-the-disk-fills"
      "The Nix daemon never collects garbage during a build, or does before the disk guard: min-free is ${toString min-free}, max-free ${toString max-free}."
      (min-free > 0 && max-free > min-free && min-free < urgent);
}
# What follows needs Linux to build or to run, so a Mac leaves it out.
// onLinux {
  # vm-first's tests run as it builds: it reads a thread's nice and policy
  # past any name, knows qemu wrapped or not and nothing else, and counts a
  # thread behind until it is both normal and at the nice asked for.
  vm-first-finds-the-vms = pkgs.callPackage ./vm-first/package.nix { };

  # clippy finds nothing in vm-first, its tests included.
  vm-first-passes-clippy = passesClippy "vm-first-passes-clippy" (
    pkgs.callPackage ./vm-first/package.nix { }
  );

  # without-syncfs's tests run as it builds: the kernel answers a program it
  # runs ENOSYS for syncfs and runs its fsync, under one more seccomp filter
  # than without it, since the daemon answers a build's syncfs as done too.
  without-syncfs-refuses-only-syncfs = pkgs.callPackage ./without-syncfs/package.nix { };

  # The door sandboxes are given in place of the daemon's socket answers as
  # Nix's daemon and takes its caller as untrusted, run as its unit runs it.
  # A Nix that renames a flag or a feature it needs leaves the door shut, or
  # worse, open to a trusted caller, and nothing else would say so.
  the-sandboxes-door-trusts-no-one =
    let
      inherit (workstation.config.systemd.user) services;
    in
    pkgs.runCommandLocal "the-sandboxes-door-trusts-no-one" { } ''
      ${lib.getExe pkgs.bash} ${./tests/the-sandboxes-door-trusts-no-one.sh} \
        ${lib.getExe' pkgs.systemd "systemd-socket-activate"} \
        ${lib.getExe' workstation.config.nix.package "nix"} \
        ${services."nix-untrusted@".serviceConfig.ExecStart}
      touch $out
    '';

  # The door's daemon, run as its socket unit runs it with the names a
  # machine gives in its unit's environment, hands a client that isn't
  # trusted only those impure-env variables, and only to a fixed-output
  # build, however the client asks, and puts no value in a warning or a log.
  # Stock Nix hands it none, so a tool that fetches private sources
  # fails from an untrusted account or a sandbox; a patch that let any name
  # through would let a client set what the daemon set for everyone's
  # downloads. The door runs the machine's own Nix, so this proves the
  # daemon's too, and the daemon's unit must carry the same names, with
  # nix.conf, which other Nixes read and warn about, carrying none.
  an-untrusted-client-passes-only-named-env =
    let
      inherit (workstation.config.systemd.user) services;
      named =
        (bareNixos [
          self.nixosModules.nix-daemon
          { jitsusama.nix-daemon.untrustedImpureEnvNames = [ "NIX_LISTED" ]; }
        ]).config;
      door = named.systemd.user.services."nix-untrusted@".environment.NIX_CONFIG or "";
      daemon = named.systemd.services.nix-daemon.environment.NIX_CONFIG or "";
      apart = door == daemon && !(named.nix.settings ? untrusted-impure-env-names);
    in
    pkgs.runCommandLocal "an-untrusted-client-passes-only-named-env" { } ''
      ${lib.optionalString (!apart) ''
        echo 'The daemon and the door get different names, or nix.conf names them.'
        exit 1
      ''}
      ${lib.getExe pkgs.bash} ${./tests/an-untrusted-client-passes-only-named-env.sh} \
        ${lib.getExe' pkgs.systemd "systemd-socket-activate"} \
        ${lib.getExe' workstation.config.nix.package "nix"} \
        ${./tests/impure-env-build.nix} \
        ${lib.escapeShellArg door} \
        ${services."nix-untrusted@".serviceConfig.ExecStart}
      touch $out
    '';

  # The machine's Nix lives through a stop that comes while it kills a child
  # with a timer behind the signal, as the daemon's process for a connection
  # kills its build hook. Stock 2.34 and 2.35 end in std::terminate there,
  # which took five builds down in one night
  # (tests/a-stopped-kill-joins-its-timer.cpp).
  a-stopped-kill-joins-its-timer =
    pkgs.runCommandCC "a-stopped-kill-joins-its-timer"
      {
        nativeBuildInputs = [ pkgs.pkg-config ];
        buildInputs = [
          workstation.config.nix.package.libs.nix-util
          pkgs.libarchive
          pkgs.nlohmann_json
        ];
      }
      ''
        $CXX ${./tests/a-stopped-kill-joins-its-timer.cpp} -o stops \
          $(pkg-config --cflags --libs nix-util)
        ./stops
        touch $out
      '';

  # The hook a Mac's Nix runs after each build signs what came back with the
  # Mac's key, so what its Linux builder built isn't refused elsewhere as
  # unsigned, and a signing that fails never fails the build
  # (tests/a-mac-signs-what-its-builder-built.sh).
  a-mac-signs-what-its-builder-built =
    pkgs.runCommandLocal "a-mac-signs-what-its-builder-built" { }
      ''
        ${lib.getExe pkgs.bash} ${./tests/a-mac-signs-what-its-builder-built.sh} \
          ${lib.getExe pkgs.bash} ${./sign-what-came-back.sh}
        touch $out
      '';

  # clippy finds nothing in without-syncfs, its tests included.
  without-syncfs-passes-clippy = passesClippy "without-syncfs-passes-clippy" (
    pkgs.callPackage ./without-syncfs/package.nix { }
  );
}
