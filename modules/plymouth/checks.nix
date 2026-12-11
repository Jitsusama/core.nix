# The checks of plymouth, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  evaluates,
  failure,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
{
  # Plymouth lets go of the screen as greetd starts, keeping the GPU open,
  # and quits from a timer counted from greetd's start rather than with the
  # boot's other jobs. So the GPU is never left closed between the splash
  # and niri, which would have the kernel put its console back for those
  # seconds. A machine without the splash keeps nixpkgs' order, greetd
  # once Plymouth has quit.
  the-splash-stays-until-niri-draws =
    let
      systemd = modules: (bareNixos ([ self.nixosModules.graphical ] ++ modules)).config.systemd;
      splash = systemd [ { jitsusama.login.account = "someone"; } ];
      plain = systemd [ ];
      waits = machine: lib.elem "plymouth-quit-wait.service" machine.services.greetd.unitConfig.After;
      timer = splash.timers.plymouth-quit;
    in
    holds "the-splash-stays-until-niri-draws"
      "Plymouth quits before niri can open the GPU, or a machine without the splash lost greetd's wait."
      (
        lib.any (lib.hasSuffix "/bin/plymouth deactivate") (
          lib.toList splash.services.greetd.serviceConfig.ExecStartPre
        )
        && !waits splash
        && splash.services.plymouth-quit.wantedBy == [ ]
        && splash.services.plymouth-quit-wait.wantedBy == [ ]
        && lib.elem "greetd.service" timer.after
        && timer.timerConfig.OnActiveSec == "10s"
        && waits plain
      );

  # The splash's fonts folder on the disk is the initrd's own, which a
  # machine with the splash turned off doesn't have: it is given none, where
  # asking for it stopped the evaluation on a name that says nothing of the
  # splash. So such a machine is evaluated whole here.
  a-machine-without-the-splash-keeps-no-fonts-for-it =
    let
      name = "a-machine-without-the-splash-keeps-no-fonts-for-it";
      machine = bareNixos [
        self.nixosModules.graphical
        {
          jitsusama.login.account = "someone";
          boot.plymouth.enable = lib.mkForce false;
        }
      ];
    in
    if machine.config.environment.etc ? "plymouth/fonts" then
      failure name "A machine with the splash turned off is still given the splash's folder of fonts."
    else
      evaluates name machine;

  # niri holds its first frame for the wallpaper, keeping on the screen what
  # the splash left, for no longer than its patch says
  # (hold-first-frame.patch), and only with a picture to wait for, asked
  # through the environment of niri's unit by the name the patch reads. Plymouth
  # quits after that, since the picture it left goes with it, and a niri
  # still holding would then show nothing at all.
  the-splash-outlasts-niris-hold =
    let
      machine =
        (bareNixos [
          self.nixosModules.graphical
          { jitsusama.login.account = "someone"; }
        ]).config;
      home = machine.home-manager.users.someone;
      unit = home.xdg.configFile."systemd/user/niri.service.d/hold-first-frame.conf" or { text = ""; };
      patch = lib.splitString "\n" (builtins.readFile ../niri/hold-first-frame.patch);
      line = lib.findFirst (lib.hasInfix "const FIRST_FRAME_HOLD") "" patch;
      named = lib.any (lib.hasInfix ''const HOLD_FIRST_FRAME_VARIABLE: &str = "NIRI_HOLD_FIRST_FRAME";'') patch;
      hold = lib.toInt (lib.head (builtins.match ".*from_secs[(]([0-9]+)[)].*" line));
      quits = lib.toInt (
        lib.removeSuffix "s" machine.systemd.timers.plymouth-quit.timerConfig.OnActiveSec
      );
    in
    holds "the-splash-outlasts-niris-hold"
      "Plymouth quits before niri's hold on its first frame can run out, niri holds with no wallpaper to wait for, or its unit asks by a name the patch doesn't read."
      (
        hold < quits
        && named
        &&
          lib.hasInfix "Environment=NIRI_HOLD_FIRST_FRAME=1" unit.text
          == (home.jitsusama.theme.wallpaper.desktop != null)
      );

  # The splash keeps systemd's lines off the console, so nothing shows
  # between the firmware's logo and the splash, which a test machine can't
  # show: its kernel writes everything to the screen, and systemd writes to
  # its serial line. A machine without the splash keeps the lines.
  the-splash-keeps-systemd-quiet =
    let
      lines =
        modules:
        !lib.elem "systemd.show_status=error"
          (bareNixos ([ self.nixosModules.graphical ] ++ modules)).config.boot.kernelParams;
    in
    holds "the-splash-keeps-systemd-quiet"
      "systemd writes its lines over the splash, or a machine without one lost them."
      (!lines [ { jitsusama.login.account = "someone"; } ] && lines [ ]);

  # What the boot tells the splash of the generation, read from each shape
  # of entry name systemd-boot can say it chose: lanzaboote's, a
  # specialisation of one, NixOS's own named by a hash, and none at all.
  # The variable is laid out as efivarfs gives it.
  the-splash-reads-the-generation-from-the-entry =
    let
      machine = bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        { jitsusama.login.account = "someone"; }
      ];
      inherit (machine.config) boot;
      selected = "/sys/firmware/efi/efivars/LoaderEntrySelected-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f";
      standIn =
        script:
        pkgs.writeText "tells-the-generation" (
          lib.replaceStrings
            [ selected (lib.getExe' boot.plymouth.package "plymouth") ]
            [ "\"$selected\"" "plymouth" ]
            script
        );
      # A stand-in for Plymouth's client, keeping what it was told.
      client = pkgs.writeShellScriptBin "plymouth" ''
        printf '%s\n' "$*" > "$told"
      '';
    in
    pkgs.runCommandLocal "the-splash-reads-the-generation-from-the-entry" { } ''
      PATH=${client}/bin:$PATH
      export told=$PWD/told

      chose() {
        printf '\007\000\000\000' > chosen
        printf '%s' "$1" | sed 's/./&\x00/g' >> chosen
        printf '\000\000' >> chosen
      }
      tells() {
        : > told
        selected=$entry ${pkgs.runtimeShell} -e "$script"
        echo "$1: $(cat told)"
        [ "$(cat told)" = "$2" ]
      }

      for script in ${standIn boot.initrd.systemd.services.plymouth-generation.script}; do
        entry=$PWD/chosen
        chose nixos-generation-192-glbpaskycnksgtrtgjna65343gjlq4bdxsvhwx6ug44f.efi
        tells "lanzaboote's" 'update --status=generation:192'
        chose nixos-generation-3-specialisation-work-glbpaskycnksgtrtgjna6534.efi
        tells "a specialisation's" 'update --status=generation:3'
        chose nixos-fc7ba0624fad4bfbf3081d51b380481d75a52f7d2c4c776a21a6cdd4f9.conf
        tells "NixOS's own" ""
        chose nixos-generation-.conf
        tells "one with no number" ""
        entry=$PWD/none
        tells "no entry" ""
      done
      touch $out
    '';
}
# What follows needs Linux to build or to run, so a Mac leaves it out.
// onLinux {
  # The boot's lock is drawn whole: its picture at each scale holds all the
  # ink the glyph has when drawn with room to spare, and is the line's height.
  boot-lock-is-whole =
    let
      machine = bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        { jitsusama.login.account = "someone"; }
      ];
      inherit (machine.config.boot.plymouth) themePackages;
      theme = (account machine).jitsusama.theme;
    in
    pkgs.runCommandLocal "boot-lock-is-whole"
      {
        nativeBuildInputs = [
          pkgs.imagemagick
          pkgs.pango.bin
        ];
        LC_ALL = "C.UTF-8";
        FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = machine.config.fonts.packages; };
      }
      ''
        ${lib.getExe pkgs.bash} ${./tests/boot-lock-is-whole.sh} ${
          lib.escapeShellArgs [
            "${lib.head themePackages}/share/plymouth/themes/jitsusama"
            "${theme.font.mono.family} ${toString theme.type.mono.large}"
          ]
        }
        touch $out
      '';

  # The splash's prompt is built as the lock's field (../quickshell/Lock.qml
  # and Prompt.qml) from the theme's sizes: Prompt.qml's row, the hairline,
  # the inset rung to the padlock's cell, and Prompt.qml's room after the
  # glyph, the step it names until it moves to the rungs, in the lead Qt
  # measures.
  the-splash-prompt-is-the-locks =
    let
      machine = bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        { jitsusama.login.account = "someone"; }
      ];
      inherit (machine.config.boot.plymouth) themePackages;
      theme = (account machine).jitsusama.theme;
    in
    pkgs.runCommandLocal "the-splash-prompt-is-the-locks"
      {
        nativeBuildInputs = [
          pkgs.imagemagick
          pkgs.pango.bin
        ];
        LC_ALL = "C.UTF-8";
        FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = machine.config.fonts.packages; };
      }
      ''
        ${lib.getExe pkgs.bash} ${./tests/the-splash-prompt-is-the-locks.sh} ${
          lib.escapeShellArgs [
            "${lib.head themePackages}/share/plymouth/themes/jitsusama"
            "${theme.font.mono.family} ${toString theme.type.mono.large}"
            theme.space.xxxl
            theme.shape.border
            theme.space.rung.inset
            theme.space.m
          ]
        }
        touch $out
      '';

  # What a shutdown tells the splash of the generation: the newest of the
  # profile's links that is the running system, itself or as one of its
  # specialisations, and nothing for a system that was never made a
  # generation. The profile and the running system are laid out under a
  # stand-in root.
  the-shutdown-names-the-running-generation =
    let
      machine = bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        { jitsusama.login.account = "someone"; }
      ];
      inherit (machine.config) boot systemd;
      plymouth = lib.getExe' boot.plymouth.package "plymouth";
      standIn = pkgs.writeText "tells-the-running-generation" (
        lib.replaceStrings
          [ "/run/current-system" "/nix/var/nix/profiles" plymouth ]
          [ "$root/current-system" "$root/profiles" "plymouth" ]
          systemd.services.plymouth-generation.script
      );
      client = pkgs.writeShellScriptBin "plymouth" ''
        printf '%s\n' "$*" > "$told"
      '';
    in
    pkgs.runCommandLocal "the-shutdown-names-the-running-generation" { } ''
      PATH=${client}/bin:$PATH
      export told=$PWD/told root=$PWD/root
      mkdir -p store/a store/b store/c/specialisation store/d store/e root/profiles
      ln -s $PWD/store/d store/c/specialisation/work
      ln -s $PWD/store/a root/profiles/system-1-link
      ln -s $PWD/store/b root/profiles/system-2-link
      ln -s $PWD/store/c root/profiles/system-3-link
      ln -s system-3-link root/profiles/system

      tells() {
        ln -sfn "$PWD/store/$2" root/current-system
        : > told
        ${pkgs.runtimeShell} -e ${standIn}
        echo "$1: $(cat told)"
        [ "$(cat told)" = "$3" ]
      }

      tells "an older generation running" b 'update --status=generation:2'
      tells "a specialisation running" d 'update --status=generation:3'
      tells "one never made a generation" e ""
      ln -s $PWD/store/b root/profiles/system-4-link
      tells "one made a generation twice" b 'update --status=generation:4'
      touch $out
    '';

  # The serif the splash sets what it's told in is among the system's fonts,
  # which a shutdown's splash reads, as well as the initrd's: without it,
  # what a shutdown waits on fell back to a sans.
  the-shutdown-splash-finds-its-serif =
    let
      machine = bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        { jitsusama.login.account = "someone"; }
      ];
      family = (account machine).jitsusama.theme.font.serif.text.family;
      system = pkgs.writeText "fonts.conf" ''
        <?xml version="1.0"?>
        <!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
        <fontconfig>
          <include>${machine.config.environment.etc.fonts.source}/conf.d</include>
        </fontconfig>
      '';
    in
    pkgs.runCommandLocal "the-shutdown-splash-finds-its-serif" { FONTCONFIG_FILE = system; } ''
      export HOME=$TMPDIR XDG_CACHE_HOME=$TMPDIR
      found=$(${lib.getExe' pkgs.fontconfig "fc-match"} -f '%{family}' ${lib.escapeShellArg family})
      echo "the system's fontconfig gives $found for ${family}"
      [ "$found" = ${lib.escapeShellArg family} ]
      touch $out
    '';

  # clippy finds nothing in what tells Plymouth of a slow boot or
  # shutdown, its tests included.
  plymouth-waits-passes-clippy = passesClippy "plymouth-waits-passes-clippy" (
    pkgs.callPackage ./waits/package.nix { }
  );
}
